use crate::config::AppConfig;
use crate::services::{
    compression::CompressionService, graph::GraphService, ingestion::IngestionService,
    realtime::RealtimeService, summarization::SummarizationService,
};
use sqlx::PgPool;

pub mod auth;
pub mod dashboard;
pub mod events;
pub mod graph;
pub mod health;
pub mod incidents;
pub mod websocket;

#[derive(Debug, Clone)]
pub struct AppState {
    pub db: PgPool,
    pub ingestion: IngestionService,
    pub summarization: SummarizationService,
    pub compression: CompressionService,
    pub graph: GraphService,
    pub realtime: RealtimeService,
    pub config: AppConfig,
}

/// Standard API response wrapper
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
