use axum::{
    extract::{State, Json, Extension, Path},
    routing::{get, post, put, delete},
    Router,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::alerting::{
    AlertingService, AlertRule, AlertChannel, Alert,
    CreateAlertRuleRequest, CreateAlertChannelRequest,
};
use crate::auth::CurrentUser;
use crate::api::{AppState, ApiResponse};
use crate::audit::AuditService;

pub fn routes() -> Router<AppState> {
    Router::new()
        // Alert Rules
        .route("/api/v1/alerting/rules", get(list_alert_rules).post(create_alert_rule))
        .route("/api/v1/alerting/rules/:id", get(get_alert_rule).delete(delete_alert_rule))
        .route("/api/v1/alerting/rules/:id/toggle", post(toggle_alert_rule))
        // Alert Channels
        .route("/api/v1/alerting/channels", get(list_alert_channels).post(create_alert_channel))
        .route("/api/v1/alerting/channels/:id", get(get_alert_channel).delete(delete_alert_channel))
        .route("/api/v1/alerting/channels/:id/test", post(test_alert_channel))
        // Alerts
        .route("/api/v1/alerting/alerts", get(list_alerts))
        .route("/api/v1/alerting/alerts/:id/acknowledge", post(acknowledge_alert))
        .route("/api/v1/alerting/alerts/:id/resolve", post(resolve_alert))
}

#[derive(Debug, Deserialize)]
struct CreateRuleRequest {
    name: String,
    description: Option<String>,
    condition_type: String,
    #[serde(default)]
    condition_config: serde_json::Value,
    severity_threshold: Option<String>,
    risk_score_min: Option<i32>,
    cooldown_minutes: i32,
    max_alerts_per_hour: i32,
    #[serde(default)]
    schedule_enabled: bool,
    #[serde(default)]
    schedule_config: serde_json::Value,
    channel_ids: Vec<Uuid>,
}

#[derive(Debug, Deserialize)]
struct CreateChannelRequest {
    name: String,
    channel_type: String,
    #[serde(default)]
    config: serde_json::Value,
}

#[derive(Debug, Deserialize)]
struct ListAlertsQuery {
    status: Option<String>,
    #[serde(default = "default_limit")]
    limit: i64,
}

fn default_limit() -> i64 {
    100
}

async fn list_alert_rules(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<serde_json::Value>>>, crate::auth::AuthError> {
    let service = AlertingService::new(state.db.clone());
    let rules_with_channels = service.list_alert_rules().await?;
    
    let result: Vec<serde_json::Value> = rules_with_channels
        .into_iter()
        .map(|(rule, channels)| {
            serde_json::json!({
                "rule": rule,
                "channels": channels,
            })
        })
        .collect();
    
    Ok(Json(ApiResponse::success(result)))
}

async fn create_alert_rule(
    Extension(user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Json(req): Json<CreateRuleRequest>,
) -> Result<Json<ApiResponse<AlertRule>>, crate::auth::AuthError> {
    let service = AlertingService::new(state.db.clone());
    
    let create_req = CreateAlertRuleRequest {
        name: req.name,
        description: req.description,
        condition_type: req.condition_type,
        condition_config: req.condition_config,
        severity_threshold: req.severity_threshold,
        risk_score_min: req.risk_score_min,
        cooldown_minutes: req.cooldown_minutes,
        max_alerts_per_hour: req.max_alerts_per_hour,
        schedule_enabled: req.schedule_enabled,
        schedule_config: req.schedule_config,
        channel_ids: req.channel_ids,
    };
    
    let rule = service.create_alert_rule(create_req, user.id).await?;
    
    // Audit log
    let _ = AuditService::new(state.db.clone())
        .log_action(Some(user.id), "alert_rule_created", "alert_rules", Some(&rule.id.to_string()))
        .await;
    
    Ok(Json(ApiResponse::success(rule)))
}

async fn get_alert_rule(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<serde_json::Value>>, crate::auth::AuthError> {
    let service = AlertingService::new(state.db.clone());
    let result = service.get_alert_rule(id).await?;
    
    match result {
        Some((rule, channels)) => {
            Ok(Json(ApiResponse::success(serde_json::json!({
                "rule": rule,
                "channels": channels,
            }))))
        }
        None => Ok(Json(ApiResponse::error("Alert rule not found"))),
    }
}

async fn delete_alert_rule(
    Extension(user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, crate::auth::AuthError> {
    let service = AlertingService::new(state.db.clone());
    let deleted = service.delete_alert_rule(id).await?;
    
    if deleted {
        // Audit log
        let _ = AuditService::new(state.db.clone())
            .log_action(Some(user.id), "alert_rule_deleted", "alert_rules", Some(&id.to_string()))
            .await;
        
        Ok(Json(ApiResponse::success(())))
    } else {
        Ok(Json(ApiResponse::error("Alert rule not found")))
    }
}

async fn toggle_alert_rule(
    Extension(user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, crate::auth::AuthError> {
    sqlx::query!(
        r#"
        UPDATE alert_rules
        SET is_active = NOT is_active, updated_at = NOW()
        WHERE id = $1
        "#,
        id
    )
    .execute(&state.db)
    .await?;
    
    // Audit log
    let _ = AuditService::new(state.db.clone())
        .log_action(Some(user.id), "alert_rule_toggled", "alert_rules", Some(&id.to_string()))
        .await;
    
    Ok(Json(ApiResponse::success(())))
}

// Alert Channels

async fn list_alert_channels(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<AlertChannel>>>, crate::auth::AuthError> {
    let service = AlertingService::new(state.db.clone());
    let channels = service.list_alert_channels().await?;
    Ok(Json(ApiResponse::success(channels)))
}

async fn create_alert_channel(
    Extension(user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Json(req): Json<CreateChannelRequest>,
) -> Result<Json<ApiResponse<AlertChannel>>, crate::auth::AuthError> {
    let service = AlertingService::new(state.db.clone());
    
    let create_req = CreateAlertChannelRequest {
        name: req.name,
        channel_type: req.channel_type,
        config: req.config,
    };
    
    let channel = service.create_alert_channel(create_req, user.id).await?;
    
    // Audit log
    let _ = AuditService::new(state.db.clone())
        .log_action(Some(user.id), "alert_channel_created", "alert_channels", Some(&channel.id.to_string()))
        .await;
    
    Ok(Json(ApiResponse::success(channel)))
}

async fn get_alert_channel(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<AlertChannel>>, crate::auth::AuthError> {
    let channel = sqlx::query_as::<_, AlertChannel>(
        r#"
        SELECT id, name, channel_type, config, is_active, created_by, created_at, updated_at
        FROM alert_channels
        WHERE id = $1
        "#
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?;
    
    match channel {
        Some(c) => Ok(Json(ApiResponse::success(c))),
        None => Ok(Json(ApiResponse::error("Alert channel not found"))),
    }
}

async fn delete_alert_channel(
    Extension(user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, crate::auth::AuthError> {
    let result = sqlx::query!(
        r#"
        DELETE FROM alert_channels
        WHERE id = $1
        "#,
        id
    )
    .execute(&state.db)
    .await?;
    
    if result.rows_affected() > 0 {
        // Audit log
        let _ = AuditService::new(state.db.clone())
            .log_action(Some(user.id), "alert_channel_deleted", "alert_channels", Some(&id.to_string()))
            .await;
        
        Ok(Json(ApiResponse::success(())))
    } else {
        Ok(Json(ApiResponse::error("Alert channel not found")))
    }
}

async fn test_alert_channel(
    Extension(user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<bool>>, crate::auth::AuthError> {
    let service = AlertingService::new(state.db.clone());
    let success = service.test_alert_channel(id).await?;
    
    // Audit log
    let _ = AuditService::new(state.db.clone())
        .log_action(Some(user.id), "alert_channel_tested", "alert_channels", Some(&id.to_string()))
        .await;
    
    Ok(Json(ApiResponse::success(success)))
}

// Alerts

async fn list_alerts(
    State(state): State<AppState>,
    axum::extract::Query(query): axum::extract::Query<ListAlertsQuery>,
) -> Result<Json<ApiResponse<Vec<Alert>>>, crate::auth::AuthError> {
    let service = AlertingService::new(state.db.clone());
    let alerts = service.list_alerts(query.status.as_deref(), query.limit).await?;
    Ok(Json(ApiResponse::success(alerts)))
}

async fn acknowledge_alert(
    Extension(user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, crate::auth::AuthError> {
    let service = AlertingService::new(state.db.clone());
    let acknowledged = service.acknowledge_alert(id, user.id).await?;
    
    if acknowledged {
        // Audit log
        let _ = AuditService::new(state.db.clone())
            .log_action(Some(user.id), "alert_acknowledged", "alerts", Some(&id.to_string()))
            .await;
        
        Ok(Json(ApiResponse::success(())))
    } else {
        Ok(Json(ApiResponse::error("Alert not found or already acknowledged")))
    }
}

async fn resolve_alert(
    Extension(user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, crate::auth::AuthError> {
    let service = AlertingService::new(state.db.clone());
    let resolved = service.resolve_alert(id, user.id).await?;
    
    if resolved {
        // Audit log
        let _ = AuditService::new(state.db.clone())
            .log_action(Some(user.id), "alert_resolved", "alerts", Some(&id.to_string()))
            .await;
        
        Ok(Json(ApiResponse::success(())))
    } else {
        Ok(Json(ApiResponse::error("Alert not found")))
    }
}
