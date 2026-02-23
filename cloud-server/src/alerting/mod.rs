use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use tracing::{info, error, warn};

pub mod channels;
pub mod templates;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AlertRule {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub condition_type: String,
    pub condition_config: serde_json::Value,
    pub severity_threshold: Option<String>,
    pub risk_score_min: Option<i32>,
    pub cooldown_minutes: i32,
    pub max_alerts_per_hour: i32,
    pub schedule_enabled: bool,
    pub schedule_config: serde_json::Value,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AlertChannel {
    pub id: Uuid,
    pub name: String,
    pub channel_type: String,
    pub config: serde_json::Value,
    pub is_active: bool,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Alert {
    pub id: Uuid,
    pub alert_rule_id: Uuid,
    pub incident_id: Option<Uuid>,
    pub status: String,
    pub severity: String,
    pub title: String,
    pub description: Option<String>,
    pub context_data: serde_json::Value,
    pub acknowledged_by: Option<Uuid>,
    pub acknowledged_at: Option<DateTime<Utc>>,
    pub resolved_by: Option<Uuid>,
    pub resolved_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertNotification {
    pub id: Uuid,
    pub alert_id: Uuid,
    pub channel_id: Uuid,
    pub status: String,
    pub recipient: String,
    pub payload: serde_json::Value,
    pub error_message: Option<String>,
    pub sent_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConditionType {
    RiskScoreThreshold,
    IncidentCreated,
    AgentOffline,
    AnomalyDetected,
    CustomQuery,
    BaselineDeviation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAlertRuleRequest {
    pub name: String,
    pub description: Option<String>,
    pub condition_type: String,
    pub condition_config: serde_json::Value,
    pub severity_threshold: Option<String>,
    pub risk_score_min: Option<i32>,
    pub cooldown_minutes: i32,
    pub max_alerts_per_hour: i32,
    pub schedule_enabled: bool,
    pub schedule_config: serde_json::Value,
    pub channel_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAlertChannelRequest {
    pub name: String,
    pub channel_type: String,
    pub config: serde_json::Value,
}

pub struct AlertingService {
    db: PgPool,
}

impl AlertingService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    // Alert Rules CRUD
    pub async fn create_alert_rule(
        &self,
        req: CreateAlertRuleRequest,
        created_by: Uuid,
    ) -> Result<AlertRule, sqlx::Error> {
        let mut tx = self.db.begin().await?;

        let rule = sqlx::query_as::<_, AlertRule>(
            r#"
            INSERT INTO alert_rules (
                name, description, is_active, condition_type, condition_config,
                severity_threshold, risk_score_min, cooldown_minutes, max_alerts_per_hour,
                schedule_enabled, schedule_config, created_by
            ) VALUES ($1, $2, true, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            RETURNING id, name, description, is_active, condition_type, condition_config,
                      severity_threshold, risk_score_min, cooldown_minutes, max_alerts_per_hour,
                      schedule_enabled, schedule_config, created_by, created_at, updated_at
            "#
        )
        .bind(&req.name)
        .bind(&req.description)
        .bind(&req.condition_type)
        .bind(&req.condition_config)
        .bind(&req.severity_threshold)
        .bind(req.risk_score_min)
        .bind(req.cooldown_minutes)
        .bind(req.max_alerts_per_hour)
        .bind(req.schedule_enabled)
        .bind(&req.schedule_config)
        .bind(created_by)
        .fetch_one(&mut *tx)
        .await?;

        // Link channels
        for channel_id in req.channel_ids {
            sqlx::query(
                r#"
                INSERT INTO alert_rule_channels (alert_rule_id, alert_channel_id)
                VALUES ($1, $2)
                "#
            )
            .bind(rule.id)
            .bind(channel_id)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(rule)
    }

    pub async fn list_alert_rules(&self) -> Result<Vec<(AlertRule, Vec<AlertChannel>)>, sqlx::Error> {
        let rules = sqlx::query_as::<_, AlertRule>(
            r#"
            SELECT id, name, description, is_active, condition_type, condition_config,
                   severity_threshold, risk_score_min, cooldown_minutes, max_alerts_per_hour,
                   schedule_enabled, schedule_config, created_by, created_at, updated_at
            FROM alert_rules
            ORDER BY created_at DESC
            "#
        )
        .fetch_all(&self.db)
        .await?;

        let mut result = Vec::new();
        for rule in rules {
            let channels = sqlx::query_as::<_, AlertChannel>(
                r#"
                SELECT c.id, c.name, c.channel_type, c.config, c.is_active, c.created_by, c.created_at, c.updated_at
                FROM alert_channels c
                JOIN alert_rule_channels arc ON c.id = arc.alert_channel_id
                WHERE arc.alert_rule_id = $1
                "#
            )
            .bind(rule.id)
            .fetch_all(&self.db)
            .await?;

            result.push((rule, channels));
        }

        Ok(result)
    }

    pub async fn get_alert_rule(&self, id: Uuid) -> Result<Option<(AlertRule, Vec<AlertChannel>)>, sqlx::Error> {
        let rule = sqlx::query_as::<_, AlertRule>(
            r#"
            SELECT id, name, description, is_active, condition_type, condition_config,
                   severity_threshold, risk_score_min, cooldown_minutes, max_alerts_per_hour,
                   schedule_enabled, schedule_config, created_by, created_at, updated_at
            FROM alert_rules
            WHERE id = $1
            "#
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await?;

        match rule {
            Some(rule) => {
                let channels = sqlx::query_as::<_, AlertChannel>(
                    r#"
                    SELECT c.id, c.name, c.channel_type, c.config, c.is_active, c.created_by, c.created_at, c.updated_at
                    FROM alert_channels c
                    JOIN alert_rule_channels arc ON c.id = arc.alert_channel_id
                    WHERE arc.alert_rule_id = $1
                    "#
                )
                .bind(rule.id)
                .fetch_all(&self.db)
                .await?;

                Ok(Some((rule, channels)))
            }
            None => Ok(None),
        }
    }

    pub async fn delete_alert_rule(&self, id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query(
            r#"
            DELETE FROM alert_rules
            WHERE id = $1
            "#
        )
        .bind(id)
        .execute(&self.db)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    // Alert Channels CRUD
    pub async fn create_alert_channel(
        &self,
        req: CreateAlertChannelRequest,
        created_by: Uuid,
    ) -> Result<AlertChannel, sqlx::Error> {
        sqlx::query_as::<_, AlertChannel>(
            r#"
            INSERT INTO alert_channels (name, channel_type, config, is_active, created_by)
            VALUES ($1, $2, $3, true, $4)
            RETURNING id, name, channel_type, config, is_active, created_by, created_at, updated_at
            "#
        )
        .bind(&req.name)
        .bind(&req.channel_type)
        .bind(&req.config)
        .bind(created_by)
        .fetch_one(&self.db)
        .await
    }

    pub async fn list_alert_channels(&self) -> Result<Vec<AlertChannel>, sqlx::Error> {
        sqlx::query_as::<_, AlertChannel>(
            r#"
            SELECT id, name, channel_type, config, is_active, created_by, created_at, updated_at
            FROM alert_channels
            ORDER BY created_at DESC
            "#
        )
        .fetch_all(&self.db)
        .await
    }

    pub async fn test_alert_channel(&self, channel_id: Uuid) -> Result<bool, sqlx::Error> {
        let channel = sqlx::query_as::<_, AlertChannel>(
            r#"
            SELECT id, name, channel_type, config, is_active, created_by, created_at, updated_at
            FROM alert_channels
            WHERE id = $1
            "#
        )
        .bind(channel_id)
        .fetch_optional(&self.db)
        .await?;

        let Some(channel) = channel else {
            return Ok(false);
        };

        // Send test notification
        let test_payload = serde_json::json!({
            "title": "Test Alert",
            "message": "This is a test notification from EdgeAI Telemetry",
            "severity": "info",
            "timestamp": Utc::now().to_rfc3339(),
        });

        match channel.channel_type.as_str() {
            "email" => {
                // Implement email sending
                info!("Would send test email to {:?}", channel.config.get("recipients"));
                Ok(true)
            }
            "slack" => {
                // Implement Slack webhook
                info!("Would send test Slack to {:?}", channel.config.get("webhook_url"));
                Ok(true)
            }
            "webhook" => {
                info!("Would send test webhook to {:?}", channel.config.get("url"));
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    // Alert Management
    pub async fn create_alert(
        &self,
        rule_id: Uuid,
        incident_id: Option<Uuid>,
        severity: &str,
        title: &str,
        description: Option<&str>,
        context_data: serde_json::Value,
    ) -> Result<Alert, sqlx::Error> {
        sqlx::query_as::<_, Alert>(
            r#"
            INSERT INTO alerts (
                alert_rule_id, incident_id, status, severity, title,
                description, context_data
            ) VALUES ($1, $2, 'fired', $3, $4, $5, $6)
            RETURNING id, alert_rule_id, incident_id, status, severity, title,
                      description, context_data, acknowledged_by, acknowledged_at,
                      resolved_by, resolved_at, created_at
            "#
        )
        .bind(rule_id)
        .bind(incident_id)
        .bind(severity)
        .bind(title)
        .bind(description)
        .bind(context_data)
        .fetch_one(&self.db)
        .await
    }

    pub async fn list_alerts(
        &self,
        status: Option<&str>,
        limit: i64,
    ) -> Result<Vec<Alert>, sqlx::Error> {
        let query = if let Some(status) = status {
            sqlx::query_as::<_, Alert>(
                r#"
                SELECT id, alert_rule_id, incident_id, status, severity, title,
                       description, context_data, acknowledged_by, acknowledged_at,
                       resolved_by, resolved_at, created_at
                FROM alerts
                WHERE status = $1
                ORDER BY created_at DESC
                LIMIT $2
                "#
            )
            .bind(status)
            .bind(limit)
            .fetch_all(&self.db)
        } else {
            sqlx::query_as::<_, Alert>(
                r#"
                SELECT id, alert_rule_id, incident_id, status, severity, title,
                       description, context_data, acknowledged_by, acknowledged_at,
                       resolved_by, resolved_at, created_at
                FROM alerts
                ORDER BY created_at DESC
                LIMIT $1
                "#
            )
            .bind(limit)
            .fetch_all(&self.db)
        };

        query.await
    }

    pub async fn acknowledge_alert(
        &self,
        alert_id: Uuid,
        user_id: Uuid,
    ) -> Result<bool, sqlx::Error> {
        let result = sqlx::query(
            r#"
            UPDATE alerts
            SET status = 'acknowledged', acknowledged_by = $2, acknowledged_at = NOW()
            WHERE id = $1 AND status = 'fired'
            "#
        )
        .bind(alert_id)
        .bind(user_id)
        .execute(&self.db)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn resolve_alert(
        &self,
        alert_id: Uuid,
        user_id: Uuid,
    ) -> Result<bool, sqlx::Error> {
        let result = sqlx::query(
            r#"
            UPDATE alerts
            SET status = 'resolved', resolved_by = $2, resolved_at = NOW()
            WHERE id = $1
            "#
        )
        .bind(alert_id)
        .bind(user_id)
        .execute(&self.db)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    // Alert Evaluation
    pub async fn evaluate_risk_score_rule(
        &self,
        risk_score: i32,
        min_threshold: i32,
    ) -> bool {
        risk_score >= min_threshold
    }

    pub async fn check_cooldown(
        &self,
        rule_id: Uuid,
        cooldown_minutes: i32,
    ) -> Result<bool, sqlx::Error> {
        let last_alert: Option<(DateTime<Utc>,)> = sqlx::query_as(
            r#"
            SELECT created_at
            FROM alerts
            WHERE alert_rule_id = $1
            ORDER BY created_at DESC
            LIMIT 1
            "#
        )
        .bind(rule_id)
        .fetch_optional(&self.db)
        .await?;

        if let Some((last_time,)) = last_alert {
            let cooldown = chrono::Duration::minutes(cooldown_minutes as i64);
            let next_allowed = last_time + cooldown;
            Ok(Utc::now() >= next_allowed)
        } else {
            Ok(true)
        }
    }

    pub async fn check_rate_limit(
        &self,
        rule_id: Uuid,
        max_per_hour: i32,
    ) -> Result<bool, sqlx::Error> {
        let count: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*)
            FROM alerts
            WHERE alert_rule_id = $1
            AND created_at > NOW() - INTERVAL '1 hour'
            "#
        )
        .bind(rule_id)
        .fetch_one(&self.db)
        .await?;

        Ok(count < max_per_hour as i64)
    }
}
