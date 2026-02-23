use axum::{
    extract::{Path, State},
    Json,
};
use serde::Serialize;
use uuid::Uuid;

use super::{ApiResponse, AppState};

#[derive(Debug, Serialize)]
pub struct IncidentDetail {
    pub id: String,
    pub identities: Vec<String>,
    pub pattern: String,
    pub risk_score: f64,
    pub status: String,
    pub detected_at: String,
}

pub async fn list_incidents(State(state): State<AppState>) -> Json<ApiResponse<Vec<IncidentDetail>>> {
    let rows = match state.incident_store.list_recent(50).await {
        Ok(r) => r,
        Err(e) => return Json(ApiResponse::error(format!("DB error: {}", e))),
    };
    
    let details: Vec<IncidentDetail> = rows.into_iter().map(|r| IncidentDetail {
        id: r.id.to_string(),
        identities: r.identities_involved,
        pattern: r.attack_pattern,
        risk_score: r.risk_score,
        status: r.status,
        detected_at: r.detected_at.to_rfc3339(),
    }).collect();
    
    Json(ApiResponse::success(details))
}

pub async fn get_incident(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Json<ApiResponse<IncidentDetail>> {
    // Query single incident
    let row: Option<super::dashboard::IncidentRow> = match sqlx::query_as(
        "SELECT * FROM incidents WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await {
        Ok(r) => r,
        Err(e) => return Json(ApiResponse::error(format!("DB error: {}", e))),
    };
    
    match row {
        Some(r) => Json(ApiResponse::success(IncidentDetail {
            id: r.id.to_string(),
            identities: r.identities_involved,
            pattern: r.attack_pattern,
            risk_score: r.risk_score,
            status: r.status,
            detected_at: r.detected_at.to_rfc3339(),
        })),
        None => Json(ApiResponse::error("Incident not found")),
    }
}
