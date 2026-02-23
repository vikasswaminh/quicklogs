use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Summarized event record (edge summarization output)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Summary {
    pub id: Uuid,
    pub identity: String,
    pub event_type: String,
    pub window_start: DateTime<Utc>,
    pub window_end: DateTime<Utc>,
    pub count: i32,
    pub baseline_score: f64,
    pub severity_distribution: serde_json::Value,
    pub metadata_samples: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

/// Request to query summaries
#[derive(Debug, Clone, Deserialize)]
pub struct SummaryQueryRequest {
    pub identity: Option<String>,
    pub event_type: Option<String>,
    pub window_start: Option<DateTime<Utc>>,
    pub window_end: Option<DateTime<Utc>>,
    pub min_count: Option<i32>,
    pub limit: Option<i64>,
}

/// Summary response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummaryResponse {
    pub id: Uuid,
    pub identity: String,
    pub event_type: String,
    pub window_start: DateTime<Utc>,
    pub window_end: DateTime<Utc>,
    pub count: i32,
    pub baseline_score: f64,
    pub severity_distribution: serde_json::Value,
}

impl From<Summary> for SummaryResponse {
    fn from(summary: Summary) -> Self {
        Self {
            id: summary.id,
            identity: summary.identity,
            event_type: summary.event_type,
            window_start: summary.window_start,
            window_end: summary.window_end,
            count: summary.count,
            baseline_score: summary.baseline_score,
            severity_distribution: summary.severity_distribution,
        }
    }
}

/// Statistics for edge summarization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummarizationStats {
    pub total_raw_events: i64,
    pub total_summaries: i64,
    pub compression_ratio: f64,
    pub top_identities: Vec<IdentityCount>,
    pub top_event_types: Vec<EventTypeCount>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityCount {
    pub identity: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventTypeCount {
    pub event_type: String,
    pub count: i64,
}
