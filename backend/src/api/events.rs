use axum::{extract::State, Json};
use serde::Serialize;

use crate::api::{ApiResponse, AppState};
use crate::models::{EventResponse, IngestBatchRequest, IngestEventRequest};
use crate::services::ingestion::IngestionError;
use validator::Validate;

#[derive(Debug, Serialize)]
pub struct IngestResponse {
    pub ingested: usize,
    pub events: Vec<EventResponse>,
}

/// Ingest a single event
pub async fn ingest_event(
    State(state): State<AppState>,
    Json(request): Json<IngestEventRequest>,
) -> Result<Json<ApiResponse<IngestResponse>>, IngestionError> {
    // In a real implementation, extract client_id from JWT or API key
    let client_id = "anonymous";

    let event = state.ingestion.ingest_event(client_id, request).await?;

    Ok(Json(ApiResponse::success(IngestResponse {
        ingested: 1,
        events: vec![event],
    })))
}

/// Ingest a batch of events
pub async fn ingest_batch(
    State(state): State<AppState>,
    Json(request): Json<IngestBatchRequest>,
) -> Result<Json<ApiResponse<IngestResponse>>, IngestionError> {
    let client_id = "anonymous";

    let events = state.ingestion.ingest_batch(client_id, request).await?;
    let count = events.len();

    Ok(Json(ApiResponse::success(IngestResponse {
        ingested: count,
        events,
    })))
}
