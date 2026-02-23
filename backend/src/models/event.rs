use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

/// Raw event received from agents
#[derive(Debug, Clone, Serialize, Deserialize, Validate, FromRow)]
pub struct RawEvent {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub source: String,
    #[validate(length(min = 1, max = 255))]
    pub identity: String,
    #[validate(length(min = 1, max = 100))]
    pub event_type: String,
    #[validate(length(min = 1, max = 50))]
    pub severity: String,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

/// Request to ingest a single event
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct IngestEventRequest {
    pub timestamp: Option<DateTime<Utc>>,
    #[validate(length(min = 1, max = 255))]
    pub source: String,
    #[validate(length(min = 1, max = 255))]
    pub identity: String,
    #[validate(length(min = 1, max = 100))]
    pub event_type: String,
    #[validate(length(min = 1, max = 50))]
    pub severity: String,
    pub metadata: Option<serde_json::Value>,
}

/// Request to ingest a batch of events
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct IngestBatchRequest {
    #[validate(length(min = 1, max = 1000))]
    pub events: Vec<IngestEventRequest>,
}

/// Event response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventResponse {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub source: String,
    pub identity: String,
    pub event_type: String,
    pub severity: String,
    pub metadata: serde_json::Value,
}

impl From<RawEvent> for EventResponse {
    fn from(event: RawEvent) -> Self {
        Self {
            id: event.id,
            timestamp: event.timestamp,
            source: event.source,
            identity: event.identity,
            event_type: event.event_type,
            severity: event.severity,
            metadata: event.metadata,
        }
    }
}

/// Event severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

impl std::fmt::Display for Severity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Severity::Critical => write!(f, "critical"),
            Severity::High => write!(f, "high"),
            Severity::Medium => write!(f, "medium"),
            Severity::Low => write!(f, "low"),
            Severity::Info => write!(f, "info"),
        }
    }
}

impl Severity {
    pub fn as_u8(&self) -> u8 {
        match self {
            Severity::Critical => 5,
            Severity::High => 4,
            Severity::Medium => 3,
            Severity::Low => 2,
            Severity::Info => 1,
        }
    }
}
