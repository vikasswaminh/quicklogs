use crate::db::summaries as summaries_db;
use crate::models::{IdentityCount, EventTypeCount, Summary, SummaryQueryRequest, SummarizationStats};
use chrono::{DateTime, Duration, Utc};
use dashmap::DashMap;
use sqlx::PgPool;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::time::interval;
use tracing::{error, info, warn};

/// Window buffer for aggregating events
#[derive(Debug, Default)]
struct WindowBuffer {
    events: Vec<BufferedEvent>,
}

#[derive(Debug, Clone)]
struct BufferedEvent {
    identity: String,
    event_type: String,
    severity: String,
    timestamp: DateTime<Utc>,
    metadata: serde_json::Value,
}

#[derive(Debug, Clone)]
pub struct SummarizationService {
    db: PgPool,
    window_buffers: Arc<DashMap<(String, String), WindowBuffer>>,
    window_seconds: u64,
}

impl SummarizationService {
    pub fn new(db: PgPool) -> Self {
        let window_seconds = 60; // 1-minute windows
        let window_buffers = Arc::new(DashMap::new());

        let service = Self {
            db: db.clone(),
            window_buffers: window_buffers.clone(),
            window_seconds,
        };

        // Start background summarization task
        service.start_summarization_task(window_buffers, window_seconds);

        service
    }

    /// Buffer an event for summarization
    pub async fn buffer_event(
        &self,
        identity: String,
        event_type: String,
        severity: String,
        timestamp: DateTime<Utc>,
        metadata: serde_json::Value,
    ) {
        let key = (identity.clone(), event_type.clone());
        let event = BufferedEvent {
            identity,
            event_type,
            severity,
            timestamp,
            metadata,
        };

        self.window_buffers
            .entry(key)
            .or_default()
            .events
            .push(event);
    }

    /// Query summaries
    pub async fn query_summaries(
        &self,
        query: &SummaryQueryRequest,
    ) -> Result<Vec<Summary>, sqlx::Error> {
        summaries_db::query_summaries(&self.db, query).await
    }

    /// Get summarization statistics
    pub async fn get_stats(&self) -> Result<SummarizationStats, sqlx::Error> {
        let (raw_count, summary_count) = summaries_db::get_summarization_stats(&self.db).await?;

        let compression_ratio = if raw_count > 0 {
            1.0 - (summary_count as f64 / raw_count as f64)
        } else {
            0.0
        };

        let top_identities = summaries_db::get_top_identities(&self.db, 10)
            .await?
            .into_iter()
            .map(|(identity, count)| IdentityCount { identity, count })
            .collect();

        let top_event_types = summaries_db::get_top_event_types(&self.db, 10)
            .await?
            .into_iter()
            .map(|(event_type, count)| EventTypeCount { event_type, count })
            .collect();

        Ok(SummarizationStats {
            total_raw_events: raw_count,
            total_summaries: summary_count,
            compression_ratio,
            top_identities,
            top_event_types,
        })
    }

    /// Start background task to flush windows periodically
    fn start_summarization_task(
        &self,
        window_buffers: Arc<DashMap<(String, String), WindowBuffer>>,
        window_seconds: u64,
    ) {
        let db = self.db.clone();

        tokio::spawn(async move {
            let mut interval = interval(tokio::time::Duration::from_secs(window_seconds));

            loop {
                interval.tick().await;

                let window_end = Utc::now();
                let window_start = window_end - Duration::seconds(window_seconds as i64);

                // Collect all buffers that need to be flushed
                let buffers_to_flush: Vec<_> = window_buffers
                    .iter()
                    .filter(|entry| !entry.value().events.is_empty())
                    .map(|entry| {
                        let key = entry.key().clone();
                        let buffer = std::mem::take(&mut entry.value_mut().events);
                        (key, buffer)
                    })
                    .collect();

                info!("Flushing {} window buffers", buffers_to_flush.len());

                for ((identity, event_type), events) in buffers_to_flush {
                    if events.is_empty() {
                        continue;
                    }

                    // Aggregate events
                    let count = events.len() as i32;
                    let severity_distribution = calculate_severity_distribution(&events);
                    let metadata_samples = serde_json::json!({
                        "sample_count": events.len().min(10),
                        "samples": events.iter().take(10).map(|e| &e.metadata).collect::<Vec<_>>()
                    });

                    // Store summary
                    match summaries_db::create_summary(
                        &db,
                        &identity,
                        &event_type,
                        window_start,
                        window_end,
                        count,
                        severity_distribution,
                        metadata_samples,
                    )
                    .await
                    {
                        Ok(_summary) => {
                            info!(
                                "Created summary for {}:{} with count {}",
                                identity, event_type, count
                            );
                        }
                        Err(e) => {
                            error!("Failed to create summary: {}", e);
                        }
                    }
                }
            }
        });
    }

    /// Get summaries for AI compression
    pub async fn get_summaries_for_window(
        &self,
        window_start: DateTime<Utc>,
        window_end: DateTime<Utc>,
    ) -> Result<Vec<Summary>, sqlx::Error> {
        summaries_db::get_summaries_for_compression(&self.db, window_start, window_end).await
    }
}

fn calculate_severity_distribution(events: &[BufferedEvent]) -> serde_json::Value {
    let mut distribution = HashMap::new();

    for event in events {
        let count = distribution.entry(event.severity.clone()).or_insert(0);
        *count += 1;
    }

    serde_json::to_value(distribution).unwrap_or(serde_json::json!({}))
}
