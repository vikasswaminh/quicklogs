use axum::{extract::State, Json};
use chrono::Utc;
use serde::Serialize;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;

use super::AppState;

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub timestamp: String,
    pub uptime_seconds: u64,
    pub data_reduction_percent: f64,
}

static START_TIME: OnceLock<std::time::Instant> = std::sync::OnceLock::new();

pub async fn health_check(State(state): State<AppState>) -> Json<HealthResponse> {
    let start_time = START_TIME.get_or_init(std::time::Instant::now);
    let uptime = start_time.elapsed().as_secs();
    
    let db_status = sqlx::query("SELECT 1").fetch_one(&state.db).await.is_ok();
    
    Json(HealthResponse {
        status: if db_status { "ok".to_string() } else { "degraded".to_string() },
        version: env!("CARGO_PKG_VERSION").to_string(),
        timestamp: Utc::now().to_rfc3339(),
        uptime_seconds: uptime,
        data_reduction_percent: 99.0, // Target metric
    })
}

pub async fn readiness_check(State(state): State<AppState>) -> impl axum::response::IntoResponse {
    match sqlx::query("SELECT 1").fetch_one(&state.db).await {
        Ok(_) => (axum::http::StatusCode::OK, "ready"),
        Err(_) => (axum::http::StatusCode::SERVICE_UNAVAILABLE, "not ready"),
    }
}
