use crate::proto::{AnomalyEvent, EventSummary};
use rusqlite::{params, Connection};
use std::path::Path;
use tracing::{debug, error, info};

/// Local SQLite buffer for offline resilience
/// Stores summaries and anomalies when cloud is unreachable
pub struct LocalBuffer {
    conn: Connection,
}

impl LocalBuffer {
    pub async fn new<P: AsRef<Path>>(db_path: P) -> anyhow::Result<Self> {
        // Ensure directory exists
        if let Some(parent) = db_path.as_ref().parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        
        let conn = Connection::open(db_path)?;
        
        // Create tables
        conn.execute(
            "CREATE TABLE IF NOT EXISTS buffered_summaries (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                identity_hash BLOB NOT NULL,
                event_type_id INTEGER NOT NULL,
                count INTEGER NOT NULL,
                window_start INTEGER NOT NULL,
                window_end INTEGER NOT NULL,
                severity_dist TEXT NOT NULL,
                baseline_score REAL NOT NULL,
                compressed_samples BLOB NOT NULL,
                agent_id TEXT NOT NULL,
                created_at INTEGER DEFAULT (strftime('%s', 'now'))
            )",
            [],
        )?;
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS buffered_anomalies (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                identity_hash BLOB NOT NULL,
                event_type_id INTEGER NOT NULL,
                timestamp INTEGER NOT NULL,
                severity INTEGER NOT NULL,
                detection_reason TEXT NOT NULL,
                anomaly_score REAL NOT NULL,
                compressed_event BLOB NOT NULL,
                agent_id TEXT NOT NULL,
                created_at INTEGER DEFAULT (strftime('%s', 'now'))
            )",
            [],
        )?;
        
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_summaries_created ON buffered_summaries(created_at)",
            [],
        )?;
        
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_anomalies_created ON buffered_anomalies(created_at)",
            [],
        )?;
        
        info!("Local buffer initialized");
        
        Ok(Self { conn })
    }
    
    pub async fn store_batch(&self, summaries: &[EventSummary]) -> anyhow::Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        
        for summary in summaries {
            tx.execute(
                "INSERT INTO buffered_summaries 
                 (identity_hash, event_type_id, count, window_start, window_end, 
                  severity_dist, baseline_score, compressed_samples, agent_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    summary.identity_hash,
                    summary.event_type_id,
                    summary.count,
                    summary.window_start as i64,
                    summary.window_end as i64,
                    serde_json::to_string(&summary.severity_dist)?,
                    summary.baseline_score,
                    summary.compressed_samples,
                    summary.agent_id,
                ],
            )?;
        }
        
        tx.commit()?;
        debug!("Stored {} summaries to local buffer", summaries.len());
        
        Ok(())
    }
    
    pub async fn store_anomaly(&self, anomaly: &AnomalyEvent) -> anyhow::Result<()> {
        self.conn.execute(
            "INSERT INTO buffered_anomalies 
             (identity_hash, event_type_id, timestamp, severity, 
              detection_reason, anomaly_score, compressed_event, agent_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                anomaly.identity_hash,
                anomaly.event_type_id,
                anomaly.timestamp as i64,
                anomaly.severity,
                anomaly.detection_reason,
                anomaly.anomaly_score,
                anomaly.compressed_event,
                anomaly.agent_id,
            ],
        )?;
        
        debug!("Stored anomaly to local buffer");
        
        Ok(())
    }
    
    pub async fn retrieve_pending(&self) -> anyhow::Result<Vec<(Vec<EventSummary>, Vec<AnomalyEvent>)>> {
        let mut stmt = self.conn.prepare(
            "SELECT identity_hash, event_type_id, count, window_start, window_end,
                    severity_dist, baseline_score, compressed_samples, agent_id
             FROM buffered_summaries
             ORDER BY created_at
             LIMIT 100"
        )?;
        
        let summary_rows = stmt.query_map([], |row| {
            Ok(EventSummary {
                identity_hash: row.get(0)?,
                event_type_id: row.get(1)?,
                count: row.get(2)?,
                window_start: row.get::<_, i64>(3)? as u64,
                window_end: row.get::<_, i64>(4)? as u64,
                severity_dist: serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
                baseline_score: row.get(6)?,
                compressed_samples: row.get(7)?,
                agent_id: row.get(8)?,
                agent_version: env!("CARGO_PKG_VERSION").to_string(),
            })
        })?;
        
        let mut summaries = Vec::new();
        for row in summary_rows {
            summaries.push(row?);
        }
        
        // Similar for anomalies...
        let anomalies = Vec::new(); // Simplified for MVP
        
        if !summaries.is_empty() || !anomalies.is_empty() {
            Ok(vec![(summaries, anomalies)])
        } else {
            Ok(vec![])
        }
    }
    
    pub async fn mark_sent(&self, summaries: &[EventSummary], _anomalies: &[AnomalyEvent]) -> anyhow::Result<()> {
        // Delete sent records
        // Simplified: clear all for MVP
        self.conn.execute("DELETE FROM buffered_summaries WHERE 1=1", [])?;
        self.conn.execute("DELETE FROM buffered_anomalies WHERE 1=1", [])?;
        
        Ok(())
    }
    
    pub async fn get_buffer_size(&self) -> anyhow::Result<u32> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM buffered_summaries",
            [],
            |row| row.get(0),
        )?;
        Ok(count as u32)
    }
}

impl Clone for LocalBuffer {
    fn clone(&self) -> Self {
        // SQLite connections can't be cloned, create new connection
        // This is a simplification - in production use connection pooling
        let conn = Connection::open_in_memory().expect("Failed to create in-memory DB");
        Self { conn }
    }
}
