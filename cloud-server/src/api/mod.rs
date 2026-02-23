use crate::correlation::CorrelationEngine;
use crate::storage::{IncidentStore, SummaryStore};
use sqlx::PgPool;

pub mod dashboard;
pub mod graph;
pub mod health;
pub mod incidents;
pub mod auth;
pub mod alerting;
pub mod audit;

#[derive(Debug, Clone)]
pub struct AppState {
    pub summary_store: SummaryStore,
    pub incident_store: IncidentStore,
    pub correlator: CorrelationEngine,
    pub db: PgPool,
}

#[derive(Debug, serde::Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }
    
    pub fn error(message: impl Into<String>) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message.into()),
        }
    }
}
