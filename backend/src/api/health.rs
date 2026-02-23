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
    pub services: ServiceStatus,
}

#[derive(Debug, Serialize)]
pub struct ServiceStatus {
    pub database: String,
    pub ingestion: String,
    pub summarization: String,
}

static START_TIME: OnceLock<std::time::Instant> = OnceLock::new();
static REQUEST_COUNT: AtomicU64 = AtomicU64::new(0);

pub fn record_request() {
    REQUEST_COUNT.fetch_add(1, Ordering::Relaxed);
}

pub fn get_request_count() -> u64 {
    REQUEST_COUNT.load(Ordering::Relaxed)
}

pub async fn health_check(State(state): State<AppState>) -> Json<HealthResponse> {
    let start_time = START_TIME.get_or_init(std::time::Instant::now);
    let uptime = start_time.elapsed().as_secs();
    
    // Check database connectivity
    let db_status = match sqlx::query("SELECT 1").fetch_one(&state.db).await {
        Ok(_) => "healthy".to_string(),
        Err(e) => format!("unhealthy: {}", e),
    };
    
    Json(HealthResponse {
        status: if db_status == "healthy" { "ok".to_string() } else { "degraded".to_string() },
        version: env!("CARGO_PKG_VERSION").to_string(),
        timestamp: Utc::now().to_rfc3339(),
        uptime_seconds: uptime,
        services: ServiceStatus {
            database: db_status,
            ingestion: "healthy".to_string(),
            summarization: "healthy".to_string(),
        },
    })
}

/// Readiness probe for Kubernetes
pub async fn readiness_check(State(state): State<AppState>) -> impl axum::response::IntoResponse {
    match sqlx::query("SELECT 1").fetch_one(&state.db).await {
        Ok(_) => (axum::http::StatusCode::OK, "ready"),
        Err(_) => (axum::http::StatusCode::SERVICE_UNAVAILABLE, "not ready"),
    }
}

/// Liveness probe for Kubernetes
pub async fn liveness_check() -> impl axum::response::IntoResponse {
    (axum::http::StatusCode::OK, "alive")
}
