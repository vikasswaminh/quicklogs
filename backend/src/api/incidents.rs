use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::api::{ApiResponse, AppState};
use crate::db::incidents as incidents_db;
use crate::models::{IncidentQueryRequest, IncidentResponse, IncidentStatus, UpdateIncidentRequest};

#[derive(Debug, Deserialize)]
pub struct ListIncidentsQuery {
    pub status: Option<String>,
    pub min_risk_score: Option<f64>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// List incidents with filtering
pub async fn list_incidents(
    State(state): State<AppState>,
    Query(query): Query<ListIncidentsQuery>,
) -> Json<ApiResponse<Vec<IncidentResponse>>> {
    let request = IncidentQueryRequest {
        status: query.status.and_then(|s| match s.as_str() {
            "open" => Some(IncidentStatus::Open),
            "investigating" => Some(IncidentStatus::Investigating),
            "resolved" => Some(IncidentStatus::Resolved),
            "closed" => Some(IncidentStatus::Closed),
            _ => None,
        }),
        min_risk_score: query.min_risk_score,
        identity: None,
        attack_pattern: None,
        limit: query.limit,
        offset: query.offset,
    };

    match incidents_db::query_incidents(&state.db, &request).await {
        Ok(incidents) => {
            let responses: Vec<IncidentResponse> =
                incidents.into_iter().map(|i| i.into()).collect();
            Json(ApiResponse::success(responses))
        }
        Err(e) => Json(ApiResponse::error(format!("Database error: {}", e))),
    }
}

/// Get a single incident by ID
pub async fn get_incident(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Json<ApiResponse<IncidentResponse>> {
    match incidents_db::get_incident_by_id(&state.db, id).await {
        Ok(Some(incident)) => Json(ApiResponse::success(incident.into())),
        Ok(None) => Json(ApiResponse::error("Incident not found")),
        Err(e) => Json(ApiResponse::error(format!("Database error: {}", e))),
    }
}

/// Update incident status
pub async fn update_incident(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(request): Json<UpdateIncidentRequest>,
) -> Json<ApiResponse<IncidentResponse>> {
    match incidents_db::update_incident_status(
        &state.db,
        id,
        request.status,
        request.resolution_notes.as_deref(),
    )
    .await
    {
        Ok(incident) => Json(ApiResponse::success(incident.into())),
        Err(e) => Json(ApiResponse::error(format!("Database error: {}", e))),
    }
}
