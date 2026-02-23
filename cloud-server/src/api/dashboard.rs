use axum::{extract::State, Json};
use serde::Serialize;

use super::{ApiResponse, AppState};

#[derive(Debug, Serialize)]
pub struct DashboardMetrics {
    pub summaries_received: i64,
    pub anomalies_received: i64,
    pub incidents_created: i64,
    pub data_reduction_percent: f64,
    pub active_agents: i64,
}

#[derive(Debug, Serialize)]
pub struct SummaryView {
    pub id: String,
    pub identity: String,
    pub event_type: String,
    pub count: i32,
    pub baseline_score: f64,
    pub agent_id: String,
    pub created_at: String,
}

pub async fn get_metrics(State(state): State<AppState>) -> Json<ApiResponse<DashboardMetrics>> {
    // Query database for metrics
    let summaries_count: (i64,) = match sqlx::query_as("SELECT COUNT(*) FROM summaries")
        .fetch_one(&state.db)
        .await
    {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::error(format!("DB error: {}", e))),
    };
    
    let incidents_count: (i64,) = match sqlx::query_as("SELECT COUNT(*) FROM incidents")
        .fetch_one(&state.db)
        .await
    {
        Ok(c) => c,
        Err(e) => return Json(ApiResponse::error(format!("DB error: {}", e))),
    };
    
    // Calculate data reduction (assuming 100x compression on average)
    let reduction = if summaries_count.0 > 0 {
        99.0 // We receive 1% of original data
    } else {
        0.0
    };
    
    Json(ApiResponse::success(DashboardMetrics {
        summaries_received: summaries_count.0,
        anomalies_received: 0, // TODO: track separately
        incidents_created: incidents_count.0,
        data_reduction_percent: reduction,
        active_agents: 1, // TODO: track from heartbeats
    }))
}

pub async fn get_summaries(State(state): State<AppState>) -> Json<ApiResponse<Vec<SummaryView>>> {
    let rows = match state.summary_store.get_recent(50).await {
        Ok(r) => r,
        Err(e) => return Json(ApiResponse::error(format!("DB error: {}", e))),
    };
    
    let views: Vec<SummaryView> = rows.into_iter().map(|r| SummaryView {
        id: r.id.to_string(),
        identity: r.identity,
        event_type: r.event_type,
        count: r.count,
        baseline_score: r.baseline_score,
        agent_id: r.agent_id,
        created_at: r.created_at.to_rfc3339(),
    }).collect();
    
    Json(ApiResponse::success(views))
}

pub async fn get_incidents(State(state): State<AppState>) -> Json<ApiResponse<Vec<IncidentView>>> {
    let rows = match state.incident_store.list_recent(20).await {
        Ok(r) => r,
        Err(e) => return Json(ApiResponse::error(format!("DB error: {}", e))),
    };
    
    let views: Vec<IncidentView> = rows.into_iter().map(|r| IncidentView {
        id: r.id.to_string(),
        identities: r.identities_involved,
        pattern: r.attack_pattern,
        risk_score: r.risk_score,
        status: r.status,
        detected_at: r.detected_at.to_rfc3339(),
    }).collect();
    
    Json(ApiResponse::success(views))
}

#[derive(Debug, Serialize)]
pub struct IncidentView {
    pub id: String,
    pub identities: Vec<String>,
    pub pattern: String,
    pub risk_score: f64,
    pub status: String,
    pub detected_at: String,
}
