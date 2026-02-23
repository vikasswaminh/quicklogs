use crate::grpc::proto::AnomalyEvent;
use crate::storage::IncidentStore;
use dashmap::DashMap;
use sqlx::PgPool;
use std::sync::Arc;
use tokio::time::{interval, Duration};
use tracing::{debug, info, warn};

/// Correlation engine that processes anomalies and creates incidents
#[derive(Debug, Clone)]
pub struct CorrelationEngine {
    db: Arc<PgPool>,
    incident_store: IncidentStore,
    /// Track recent anomalies per identity for correlation
    identity_anomalies: Arc<DashMap<String, Vec<AnomalyRecord>>>,
}

#[derive(Debug, Clone)]
struct AnomalyRecord {
    timestamp: chrono::DateTime<chrono::Utc>,
    event_type: String,
    score: f64,
    reason: String,
}

impl CorrelationEngine {
    pub fn new(db: PgPool, incident_store: IncidentStore) -> Self {
        let engine = Self {
            db: Arc::new(db),
            incident_store,
            identity_anomalies: Arc::new(DashMap::new()),
        };
        
        // Start cleanup task
        engine.start_cleanup_task();
        
        engine
    }
    
    pub async fn process_anomaly(&self, anomaly: &AnomalyEvent) -> anyhow::Result<()> {
        let identity = format!("{:x?}", &anomaly.identity_hash[..8]);
        let event_type = format!("type_{}", anomaly.event_type_id);
        
        debug!(
            "Processing anomaly: identity={}, type={}, score={}",
            identity, event_type, anomaly.anomaly_score
        );
        
        // Record anomaly
        let record = AnomalyRecord {
            timestamp: chrono::DateTime::from_timestamp(anomaly.timestamp as i64, 0)
                .unwrap_or_else(|| chrono::Utc::now()),
            event_type: event_type.clone(),
            score: anomaly.anomaly_score,
            reason: anomaly.detection_reason.clone(),
        };
        
        let mut anomalies = self.identity_anomalies
            .entry(identity.clone())
            .or_default();
        anomalies.push(record);
        
        // Check for patterns
        self.check_patterns(&identity, &anomalies).await?;
        
        Ok(())
    }
    
    async fn check_patterns(
        &self,
        identity: &str,
        anomalies: &[AnomalyRecord],
    ) -> anyhow::Result<()> {
        let now = chrono::Utc::now();
        let window_start = now - Duration::from_secs(300); // 5 min window
        
        // Filter recent anomalies
        let recent: Vec<_> = anomalies.iter()
            .filter(|a| a.timestamp > window_start)
            .collect();
        
        // Pattern 1: Brute Force (multiple auth failures)
        let auth_failures = recent.iter()
            .filter(|a| a.reason.contains("auth") || a.reason.contains("login"))
            .count();
        
        if auth_failures >= 5 {
            info!("Detected brute force pattern for {}", identity);
            self.incident_store.create_incident(
                identity,
                "brute_force_attempt",
                85.0,
            ).await?;
        }
        
        // Pattern 2: Severity Burst (multiple high severity)
        let high_severity = recent.iter()
            .filter(|a| a.score >= 70.0)
            .count();
        
        if high_severity >= 3 {
            info!("Detected severity burst for {}", identity);
            self.incident_store.create_incident(
                identity,
                "severity_burst",
                75.0,
            ).await?;
        }
        
        // Pattern 3: Unusual Activity Mix
        let unique_types: std::collections::HashSet<_> = recent.iter()
            .map(|a| &a.event_type)
            .collect();
        
        if unique_types.len() >= 5 {
            info!("Detected unusual activity mix for {}", identity);
            self.incident_store.create_incident(
                identity,
                "unusual_activity_mix",
                70.0,
            ).await?;
        }
        
        Ok(())
    }
    
    fn start_cleanup_task(&self) {
        let anomalies = self.identity_anomalies.clone();
        
        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(600)); // 10 minutes
            
            loop {
                interval.tick().await;
                
                let cutoff = chrono::Utc::now() - Duration::from_secs(3600); // 1 hour
                
                anomalies.retain(|_, records| {
                    records.retain(|r| r.timestamp > cutoff);
                    !records.is_empty()
                });
                
                debug!("Cleaned up old anomaly records");
            }
        });
    }
}
