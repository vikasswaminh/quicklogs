use axum::{extract::State, Json};
use serde::Serialize;

use crate::api::{ApiResponse, AppState};
use crate::db::{graph as graph_db, incidents as incidents_db};
use crate::models::{AttackPatternCount};

#[derive(Debug, Serialize)]
pub struct DashboardMetrics {
    pub events_ingested_today: i64,
    pub events_per_second: f64,
    pub active_incidents: i64,
    pub critical_incidents: i64,
    pub graph_nodes: i64,
    pub graph_edges: i64,
    pub compression_ratio: f64,
}

#[derive(Debug, Serialize)]
pub struct DashboardSummary {
    pub recent_incidents: Vec<crate::models::IncidentResponse>,
    pub top_attack_patterns: Vec<AttackPatternCount>,
    pub graph_stats: serde_json::Value,
    pub incident_stats: serde_json::Value,
}

/// Get dashboard metrics
pub async fn get_metrics(State(state): State<AppState>) -> Json<ApiResponse<DashboardMetrics>> {
    // Get incident stats
    let incident_stats = match incidents_db::get_incident_stats(&state.db).await {
        Ok(stats) => stats,
        Err(e) => {
            return Json(ApiResponse::error(format!("Database error: {}", e)));
        }
    };

    // Get graph stats
    let graph_stats = match graph_db::get_graph_stats(&state.db).await {
        Ok(stats) => stats,
        Err(e) => {
            return Json(ApiResponse::error(format!("Database error: {}", e)));
        }
    };

    let metrics = DashboardMetrics {
        events_ingested_today: 0, // TODO: Implement
        events_per_second: 0.0,   // TODO: Implement
        active_incidents: incident_stats
            .get("open_incidents")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
        critical_incidents: incident_stats
            .get("critical_count")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
        graph_nodes: graph_stats
            .get("total_nodes")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
        graph_edges: graph_stats
            .get("total_edges")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
        compression_ratio: 0.0, // TODO: Get from summarization service
    };

    Json(ApiResponse::success(metrics))
}

/// Get dashboard summary
pub async fn get_summary(State(state): State<AppState>) -> Json<ApiResponse<DashboardSummary>> {
    // Get recent high-risk incidents
    let recent_incidents = match state.compression.get_high_risk_incidents(10).await {
        Ok(incidents) => incidents.into_iter().map(|i| i.into()).collect(),
        Err(e) => {
            return Json(ApiResponse::error(format!("Database error: {}", e)));
        }
    };

    // Get top attack patterns
    let top_attack_patterns = match incidents_db::get_top_attack_patterns(&state.db, 5).await {
        Ok(patterns) => patterns
            .into_iter()
            .map(|(pattern, count)| AttackPatternCount { pattern, count })
            .collect(),
        Err(e) => {
            return Json(ApiResponse::error(format!("Database error: {}", e)));
        }
    };

    // Get graph stats
    let graph_stats = match graph_db::get_graph_stats(&state.db).await {
        Ok(stats) => stats,
        Err(e) => {
            return Json(ApiResponse::error(format!("Database error: {}", e)));
        }
    };

    // Get incident stats
    let incident_stats = match incidents_db::get_incident_stats(&state.db).await {
        Ok(stats) => stats,
        Err(e) => {
            return Json(ApiResponse::error(format!("Database error: {}", e)));
        }
    };

    Json(ApiResponse::success(DashboardSummary {
        recent_incidents,
        top_attack_patterns,
        graph_stats,
        incident_stats,
    }))
}
