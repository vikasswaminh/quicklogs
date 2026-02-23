use crate::grpc::proto::{AnomalyEvent, EventSummary};
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use std::sync::Arc;
use tracing::{debug, error};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct SummaryStore {
    db: Arc<PgPool>,
}

impl SummaryStore {
    pub fn new(db: PgPool) -> Self {
        Self { db: Arc::new(db) }
    }
    
    pub async fn store_summary(&self, summary: &EventSummary) -> anyhow::Result<()> {
        // Decompress samples for storage
        let samples = if summary.compressed_samples.is_empty() {
            serde_json::json!({})
        } else {
            match zstd::decode_all(&summary.compressed_samples[..]) {
                Ok(decompressed) => {
                    serde_json::from_slice(&decompressed).unwrap_or(serde_json::json!({}))
                }
                Err(e) => {
                    error!("Failed to decompress samples: {}", e);
                    serde_json::json!({})
                }
            }
        };
        
        let id = Uuid::new_v4();
        let identity = format!("{:x?}", &summary.identity_hash[..8.min(summary.identity_hash.len())]);
        let event_type = format!("type_{}", summary.event_type_id);
        
        sqlx::query(
            r#"
            INSERT INTO summaries 
            (id, identity, event_type, window_start, window_end, count, baseline_score, 
             severity_distribution, metadata_samples, agent_id, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            "#
        )
        .bind(id)
        .bind(identity)
        .bind(event_type)
        .bind(chrono::DateTime::from_timestamp(summary.window_start as i64, 0))
        .bind(chrono::DateTime::from_timestamp(summary.window_end as i64, 0))
        .bind(summary.count as i32)
        .bind(summary.baseline_score)
        .bind(serde_json::to_value(&summary.severity_dist)?)
        .bind(samples)
        .bind(&summary.agent_id)
        .bind(Utc::now())
        .execute(&*self.db)
        .await?;
        
        debug!("Stored summary: {}", id);
        Ok(())
    }
    
    pub async fn get_recent(&self, limit: i64) -> anyhow::Result<Vec<SummaryRow>> {
        let rows = sqlx::query_as::<_, SummaryRow>(
            "SELECT * FROM summaries ORDER BY created_at DESC LIMIT $1"
        )
        .bind(limit)
        .fetch_all(&*self.db)
        .await?;
        
        Ok(rows)
    }
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct SummaryRow {
    pub id: Uuid,
    pub identity: String,
    pub event_type: String,
    pub window_start: DateTime<Utc>,
    pub window_end: DateTime<Utc>,
    pub count: i32,
    pub baseline_score: f64,
    pub agent_id: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct IncidentStore {
    db: Arc<PgPool>,
}

impl IncidentStore {
    pub fn new(db: PgPool) -> Self {
        Self { db: Arc::new(db) }
    }
    
    pub async fn create_incident(
        &self,
        identity: &str,
        pattern: &str,
        risk_score: f64,
    ) -> anyhow::Result<Uuid> {
        let id = Uuid::new_v4();
        
        sqlx::query(
            r#"
            INSERT INTO incidents 
            (id, identities_involved, attack_pattern, risk_score, status, detected_at, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#
        )
        .bind(id)
        .bind(vec![identity.to_string()])
        .bind(pattern)
        .bind(risk_score)
        .bind("open")
        .bind(Utc::now())
        .bind(Utc::now())
        .bind(Utc::now())
        .execute(&*self.db)
        .await?;
        
        debug!("Created incident: {}", id);
        Ok(id)
    }
    
    pub async fn list_recent(&self, limit: i64) -> anyhow::Result<Vec<IncidentRow>> {
        let rows = sqlx::query_as::<_, IncidentRow>(
            "SELECT * FROM incidents ORDER BY detected_at DESC LIMIT $1"
        )
        .bind(limit)
        .fetch_all(&*self.db)
        .await?;
        
        Ok(rows)
    }
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct IncidentRow {
    pub id: Uuid,
    pub identities_involved: Vec<String>,
    pub attack_pattern: String,
    pub risk_score: f64,
    pub status: String,
    pub detected_at: DateTime<Utc>,
}
