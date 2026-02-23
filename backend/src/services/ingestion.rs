use crate::db::events as events_db;
use crate::models::{EventResponse, IngestBatchRequest, IngestEventRequest, RawEvent};
use dashmap::DashMap;
use sqlx::PgPool;
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::time::{interval, Duration, Instant};
use tracing::{error, info, warn};

/// Rate limiting bucket
#[derive(Debug)]
struct RateBucket {
    count: u32,
    reset_at: Instant,
}

#[derive(Debug, Clone)]
pub struct IngestionService {
    db: PgPool,
    rate_limits: Arc<DashMap<String, RateBucket>>,
    event_tx: mpsc::Sender<RawEvent>,
}

impl IngestionService {
    pub fn new(db: PgPool) -> Self {
        let (event_tx, mut event_rx) = mpsc::channel(10000);
        let rate_limits = Arc::new(DashMap::new());

        let service = Self {
            db: db.clone(),
            rate_limits: rate_limits.clone(),
            event_tx,
        };

        // Start background tasks
        service.start_rate_limit_cleanup(rate_limits.clone());

        // Start event processing task
        tokio::spawn(async move {
            while let Some(event) = event_rx.recv().await {
                // Process event - can be extended for async processing
                let _ = event;
            }
        });

        service
    }

    /// Ingest a single event
    pub async fn ingest_event(
        &self,
        client_id: &str,
        request: IngestEventRequest,
    ) -> Result<EventResponse, IngestionError> {
        // Check rate limit
        self.check_rate_limit(client_id).await?;

        // Validate event
        request
            .validate()
            .map_err(|e| IngestionError::Validation(e.to_string()))?;

        // Store in database
        let event = events_db::insert_event(&self.db, &request)
            .await
            .map_err(|e| IngestionError::Database(e.to_string()))?;

        // Send to processing pipeline
        let _ = self.event_tx.send(event.clone()).await;

        Ok(event.into())
    }

    /// Ingest a batch of events
    pub async fn ingest_batch(
        &self,
        client_id: &str,
        request: IngestBatchRequest,
    ) -> Result<Vec<EventResponse>, IngestionError> {
        // Check rate limit for batch (count each event)
        for _ in 0..request.events.len() {
            self.check_rate_limit(client_id).await?;
        }

        // Validate batch
        if request.events.is_empty() {
            return Err(IngestionError::Validation(
                "Batch cannot be empty".to_string(),
            ));
        }

        if request.events.len() > 1000 {
            return Err(IngestionError::Validation(
                "Batch too large (max 1000)".to_string(),
            ));
        }

        // Store in database
        let events = events_db::insert_events_batch(&self.db, &request.events)
            .await
            .map_err(|e| IngestionError::Database(e.to_string()))?;

        // Send to processing pipeline
        for event in &events {
            let _ = self.event_tx.send(event.clone()).await;
        }

        Ok(events.into_iter().map(|e| e.into()).collect())
    }

    /// Check rate limit for a client
    async fn check_rate_limit(&self, client_id: &str) -> Result<(), IngestionError> {
        const MAX_REQUESTS_PER_MINUTE: u32 = 10000;
        const WINDOW_SECONDS: u64 = 60;

        let now = Instant::now();
        let mut bucket = self
            .rate_limits
            .entry(client_id.to_string())
            .or_insert(RateBucket {
                count: 0,
                reset_at: now + Duration::from_secs(WINDOW_SECONDS),
            });

        // Reset if window expired
        if now > bucket.reset_at {
            bucket.count = 0;
            bucket.reset_at = now + Duration::from_secs(WINDOW_SECONDS);
        }

        // Check limit
        if bucket.count >= MAX_REQUESTS_PER_MINUTE {
            return Err(IngestionError::RateLimited);
        }

        bucket.count += 1;
        Ok(())
    }

    /// Start background task to cleanup rate limit buckets
    fn start_rate_limit_cleanup(&self, rate_limits: Arc<DashMap<String, RateBucket>>) {
        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(300)); // Cleanup every 5 minutes

            loop {
                interval.tick().await;

                let now = Instant::now();
                rate_limits.retain(|_, bucket| now < bucket.reset_at);

                info!(
                    "Rate limit cleanup completed, {} buckets remaining",
                    rate_limits.len()
                );
            }
        });
    }

    /// Get the event sender for other services
    pub fn get_event_sender(&self) -> mpsc::Sender<RawEvent> {
        self.event_tx.clone()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum IngestionError {
    #[error("Rate limit exceeded")]
    RateLimited,

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Database error: {0}")]
    Database(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl axum::response::IntoResponse for IngestionError {
    fn into_response(self) -> axum::response::Response {
        use axum::http::StatusCode;
        use axum::Json;
        use serde_json::json;

        let (status, message) = match self {
            IngestionError::RateLimited => (StatusCode::TOO_MANY_REQUESTS, "Rate limit exceeded"),
            IngestionError::Validation(_) => (StatusCode::BAD_REQUEST, "Validation error"),
            IngestionError::Database(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Database error"),
            IngestionError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Internal error"),
        };

        let body = Json(json!({
            "error": message,
            "details": self.to_string()
        }));

        (status, body).into_response()
    }
}
