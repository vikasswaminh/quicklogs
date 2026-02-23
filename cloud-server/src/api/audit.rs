use axum::{
    extract::{State, Extension, Path, Query},
    routing::get,
    Router,
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::net::IpAddr;

use crate::audit::{AuditService, AuditLog, AuditLogFilter, AuditStats, ExportFormat};
use crate::auth::CurrentUser;
use crate::api::{AppState, ApiResponse};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/audit/logs", get(query_audit_logs))
        .route("/api/v1/audit/logs/:id", get(get_audit_log))
        .route("/api/v1/audit/stats", get(get_audit_stats))
        .route("/api/v1/audit/export", get(export_audit_logs))
}

#[derive(Debug, Deserialize)]
struct AuditLogQueryParams {
    user_id: Option<Uuid>,
    action: Option<String>,
    resource_type: Option<String>,
    resource_id: Option<String>,
    start_time: Option<DateTime<Utc>>,
    end_time: Option<DateTime<Utc>>,
    #[serde(default = "default_limit")]
    limit: i64,
    #[serde(default)]
    offset: i64,
}

#[derive(Debug, Deserialize)]
struct AuditStatsQueryParams {
    start_time: Option<DateTime<Utc>>,
    end_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
struct ExportQueryParams {
    format: ExportFormat,
    start_time: Option<DateTime<Utc>>,
    end_time: Option<DateTime<Utc>>,
}

fn default_limit() -> i64 {
    100
}

async fn query_audit_logs(
    State(state): State<AppState>,
    Query(params): Query<AuditLogQueryParams>,
) -> Result<Json<ApiResponse<Vec<AuditLog>>>, crate::auth::AuthError> {
    let service = AuditService::new(state.db.clone());
    
    let filter = AuditLogFilter {
        user_id: params.user_id,
        action: params.action,
        resource_type: params.resource_type,
        resource_id: params.resource_id,
        start_time: params.start_time,
        end_time: params.end_time,
        ip_address: None,
    };
    
    let logs = service.query_logs(filter, params.limit, params.offset).await?;
    Ok(Json(ApiResponse::success(logs)))
}

async fn get_audit_log(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<AuditLog>>, crate::auth::AuthError> {
    let log = sqlx::query_as::<_, AuditLog>(
        r#"
        SELECT * FROM audit_logs WHERE id = $1
        "#
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?;
    
    match log {
        Some(l) => Ok(Json(ApiResponse::success(l))),
        None => Ok(Json(ApiResponse::error("Audit log not found"))),
    }
}

async fn get_audit_stats(
    State(state): State<AppState>,
    Query(params): Query<AuditStatsQueryParams>,
) -> Result<Json<ApiResponse<AuditStats>>, crate::auth::AuthError> {
    let service = AuditService::new(state.db.clone());
    
    let end_time = params.end_time.unwrap_or_else(Utc::now);
    let start_time = params.start_time.unwrap_or_else(|| end_time - chrono::Duration::days(7));
    
    let stats = service.get_stats(start_time, end_time).await?;
    Ok(Json(ApiResponse::success(stats)))
}

async fn export_audit_logs(
    Extension(user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Query(params): Query<ExportQueryParams>,
) -> Result<Json<ApiResponse<String>>, crate::auth::AuthError> {
    let service = AuditService::new(state.db.clone());
    
    let end_time = params.end_time.unwrap_or_else(Utc::now);
    let start_time = params.start_time.unwrap_or_else(|| end_time - chrono::Duration::days(30));
    
    let filter = AuditLogFilter {
        user_id: None,
        action: None,
        resource_type: None,
        resource_id: None,
        start_time: Some(start_time),
        end_time: Some(end_time),
        ip_address: None,
    };
    
    let export_data = service.export_logs(filter, params.format).await?;
    
    // Audit the export action
    let _ = service.log_action(
        Some(user.id),
        "audit_logs_exported",
        "audit",
        None,
    ).await;
    
    Ok(Json(ApiResponse::success(export_data)))
}
