use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::net::IpAddr;
use tracing::{info, debug};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AuditLog {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub user_id: Option<Uuid>,
    pub user_email: Option<String>,
    pub api_key_id: Option<Uuid>,
    pub session_id: Option<String>,
    pub ip_address: Option<IpAddr>,
    pub user_agent: Option<String>,
    pub action: String,
    pub resource_type: String,
    pub resource_id: Option<String>,
    pub request_method: Option<String>,
    pub request_path: Option<String>,
    pub request_body: Option<serde_json::Value>,
    pub response_status: Option<i32>,
    pub old_values: Option<serde_json::Value>,
    pub new_values: Option<serde_json::Value>,
    pub metadata: serde_json::Value,
    pub integrity_hash: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAuditLogRequest {
    pub user_id: Option<Uuid>,
    pub user_email: Option<String>,
    pub api_key_id: Option<Uuid>,
    pub session_id: Option<String>,
    pub ip_address: Option<IpAddr>,
    pub user_agent: Option<String>,
    pub action: String,
    pub resource_type: String,
    pub resource_id: Option<String>,
    pub request_method: Option<String>,
    pub request_path: Option<String>,
    pub request_body: Option<serde_json::Value>,
    pub response_status: Option<i32>,
    pub old_values: Option<serde_json::Value>,
    pub new_values: Option<serde_json::Value>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogFilter {
    pub user_id: Option<Uuid>,
    pub action: Option<String>,
    pub resource_type: Option<String>,
    pub resource_id: Option<String>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
    pub ip_address: Option<IpAddr>,
}

pub struct AuditService {
    db: PgPool,
}

impl AuditService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// Create a new audit log entry
    pub async fn log(&self, req: CreateAuditLogRequest) -> Result<AuditLog, sqlx::Error> {
        let metadata = req.metadata.unwrap_or_else(|| serde_json::json!({}));
        
        // Generate integrity hash (simplified - in production use HMAC)
        let integrity_input = format!(
            "{}:{}:{}:{}:{}",
            req.user_id.map(|u| u.to_string()).unwrap_or_default(),
            &req.action,
            &req.resource_type,
            req.resource_id.as_deref().unwrap_or(""),
            Utc::now().timestamp_millis()
        );
        let integrity_hash = format!("{:x}", md5::compute(integrity_input));

        sqlx::query_as::<_, AuditLog>(
            r#"
            INSERT INTO audit_logs (
                timestamp, user_id, user_email, api_key_id, session_id,
                ip_address, user_agent, action, resource_type, resource_id,
                request_method, request_path, request_body, response_status,
                old_values, new_values, metadata, integrity_hash
            ) VALUES (
                NOW(), $1, $2, $3, $4, $5, $6, $7, $8, $9,
                $10, $11, $12, $13, $14, $15, $16, $17
            )
            RETURNING *
            "#
        )
        .bind(req.user_id)
        .bind(req.user_email)
        .bind(req.api_key_id)
        .bind(req.session_id)
        .bind(req.ip_address)
        .bind(req.user_agent)
        .bind(req.action)
        .bind(req.resource_type)
        .bind(req.resource_id)
        .bind(req.request_method)
        .bind(req.request_path)
        .bind(req.request_body)
        .bind(req.response_status)
        .bind(req.old_values)
        .bind(req.new_values)
        .bind(metadata)
        .bind(integrity_hash)
        .fetch_one(&self.db)
        .await
    }

    /// Quick log method for common actions
    pub async fn log_action(
        &self,
        user_id: Option<Uuid>,
        action: &str,
        resource_type: &str,
        resource_id: Option<&str>,
    ) -> Result<(), sqlx::Error> {
        self.log(CreateAuditLogRequest {
            user_id,
            user_email: None,
            api_key_id: None,
            session_id: None,
            ip_address: None,
            user_agent: None,
            action: action.to_string(),
            resource_type: resource_type.to_string(),
            resource_id: resource_id.map(String::from),
            request_method: None,
            request_path: None,
            request_body: None,
            response_status: None,
            old_values: None,
            new_values: None,
            metadata: None,
        }).await?;
        Ok(())
    }

    /// Query audit logs with filters
    pub async fn query_logs(
        &self,
        filter: AuditLogFilter,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<AuditLog>, sqlx::Error> {
        let mut conditions = vec!["1=1".to_string()];
        
        if filter.user_id.is_some() {
            conditions.push("user_id = $1".to_string());
        }
        if filter.action.is_some() {
            conditions.push(format!("action = ${}", conditions.len() + 1));
        }
        if filter.resource_type.is_some() {
            conditions.push(format!("resource_type = ${}", conditions.len() + 1));
        }
        if filter.start_time.is_some() {
            conditions.push(format!("timestamp >= ${}", conditions.len() + 1));
        }
        if filter.end_time.is_some() {
            conditions.push(format!("timestamp <= ${}", conditions.len() + 1));
        }

        let where_clause = conditions.join(" AND ");
        let query = format!(
            r#"
            SELECT id, timestamp, user_id, user_email, api_key_id, session_id,
                   ip_address, user_agent, action, resource_type, resource_id,
                   request_method, request_path, request_body, response_status,
                   old_values, new_values, metadata, integrity_hash
            FROM audit_logs
            WHERE {}
            ORDER BY timestamp DESC
            LIMIT ${} OFFSET ${}
            "#,
            where_clause,
            conditions.len() + 1,
            conditions.len() + 2
        );

        let mut sql_query = sqlx::query_as::<_, AuditLog>(&query);

        if let Some(user_id) = filter.user_id {
            sql_query = sql_query.bind(user_id);
        }
        if let Some(action) = filter.action {
            sql_query = sql_query.bind(action);
        }
        if let Some(resource_type) = filter.resource_type {
            sql_query = sql_query.bind(resource_type);
        }
        if let Some(start_time) = filter.start_time {
            sql_query = sql_query.bind(start_time);
        }
        if let Some(end_time) = filter.end_time {
            sql_query = sql_query.bind(end_time);
        }

        sql_query
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.db)
            .await
    }

    /// Get audit log statistics
    pub async fn get_stats(
        &self,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
    ) -> Result<AuditStats, sqlx::Error> {
        let total_count: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*)
            FROM audit_logs
            WHERE timestamp BETWEEN $1 AND $2
            "#
        )
        .bind(start_time)
        .bind(end_time)
        .fetch_one(&self.db)
        .await?;

        let action_counts: Vec<(String, i64)> = sqlx::query_as(
            r#"
            SELECT action, COUNT(*) as count
            FROM audit_logs
            WHERE timestamp BETWEEN $1 AND $2
            GROUP BY action
            ORDER BY count DESC
            LIMIT 10
            "#
        )
        .bind(start_time)
        .bind(end_time)
        .fetch_all(&self.db)
        .await?;

        let resource_counts: Vec<(String, i64)> = sqlx::query_as(
            r#"
            SELECT resource_type, COUNT(*) as count
            FROM audit_logs
            WHERE timestamp BETWEEN $1 AND $2
            GROUP BY resource_type
            ORDER BY count DESC
            LIMIT 10
            "#
        )
        .bind(start_time)
        .bind(end_time)
        .fetch_all(&self.db)
        .await?;

        Ok(AuditStats {
            total_count,
            action_counts,
            resource_counts,
            start_time,
            end_time,
        })
    }

    /// Verify log integrity
    pub async fn verify_integrity(&self, log_id: Uuid) -> Result<bool, sqlx::Error> {
        let log: Option<AuditLog> = sqlx::query_as(
            r#"
            SELECT * FROM audit_logs WHERE id = $1
            "#
        )
        .bind(log_id)
        .fetch_optional(&self.db)
        .await?;

        if let Some(log) = log {
            let integrity_input = format!(
                "{}:{}:{}:{}:{}",
                log.user_id.map(|u| u.to_string()).unwrap_or_default(),
                &log.action,
                &log.resource_type,
                log.resource_id.as_deref().unwrap_or(""),
                log.timestamp.timestamp_millis()
            );
            let computed_hash = format!("{:x}", md5::compute(integrity_input));
            
            Ok(computed_hash == log.integrity_hash.unwrap_or_default())
        } else {
            Ok(false)
        }
    }

    /// Export audit logs
    pub async fn export_logs(
        &self,
        filter: AuditLogFilter,
        format: ExportFormat,
    ) -> Result<String, sqlx::Error> {
        let logs = self.query_logs(filter, 10000, 0).await?;

        match format {
            ExportFormat::Json => {
                Ok(serde_json::to_string_pretty(&logs).unwrap_or_default())
            }
            ExportFormat::Csv => {
                let mut csv = String::from("timestamp,user_email,action,resource_type,resource_id,ip_address\n");
                for log in logs {
                    csv.push_str(&format!(
                        "{},{},{},{},{},{}\n",
                        log.timestamp.to_rfc3339(),
                        log.user_email.as_deref().unwrap_or(""),
                        log.action,
                        log.resource_type,
                        log.resource_id.as_deref().unwrap_or(""),
                        log.ip_address.map(|ip| ip.to_string()).unwrap_or_default()
                    ));
                }
                Ok(csv)
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditStats {
    pub total_count: i64,
    pub action_counts: Vec<(String, i64)>,
    pub resource_counts: Vec<(String, i64)>,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExportFormat {
    Json,
    Csv,
}

// Re-export md5 for integrity hashing
use md5;
