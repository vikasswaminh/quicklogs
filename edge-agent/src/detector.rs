use crate::proto::AnomalyEvent;
use crate::RawEvent;
use blake3::Hasher;
use std::collections::VecDeque;
use tracing::debug;

/// Local anomaly detector using simple threshold-based rules
/// For MVP: no ML, just rules. Future: Isolation Forest
pub struct AnomalyDetector {
    threshold: f64,
    baseline_window: usize,
    
    // Per-identity baselines
    identity_stats: dashmap::DashMap<String, IdentityStats>,
}

struct IdentityStats {
    event_counts: VecDeque<u32>,
    event_types: std::collections::HashSet<String>,
    last_seen: chrono::DateTime<chrono::Utc>,
}

impl AnomalyDetector {
    pub fn new(threshold: f64, baseline_window: usize) -> Self {
        Self {
            threshold,
            baseline_window,
            identity_stats: dashmap::DashMap::new(),
        }
    }
    
    /// Check if event is anomalous
    /// Returns Some(AnomalyEvent) if anomaly detected
    pub fn check(&mut self, event: &RawEvent) -> Option<AnomalyEvent> {
        let mut stats = self.identity_stats.entry(event.identity.clone()).or_insert_with(|| {
            IdentityStats::new()
        });
        
        // Update stats
        stats.update(event);
        
        // Check anomaly conditions
        let mut anomaly_score = 0.0;
        let mut reasons = Vec::new();
        
        // Condition 1: Volume anomaly (more than 3x baseline)
        let avg_count = stats.average_count();
        if avg_count > 0.0 && stats.current_count() as f64 > avg_count * 3.0 {
            anomaly_score += 30.0;
            reasons.push("volume_spike".to_string());
        }
        
        // Condition 2: Unusual event type
        if !stats.has_seen_type(&event.event_type) {
            anomaly_score += 20.0;
            reasons.push("new_event_type".to_string());
        }
        
        // Condition 3: High severity burst
        if event.severity == "critical" || event.severity == "high" {
            let recent_high_severity = stats.recent_high_severity_count();
            if recent_high_severity >= 3 {
                anomaly_score += 40.0;
                reasons.push("severity_burst".to_string());
            }
        }
        
        // Condition 4: Time-based anomaly (events at unusual hours)
        let hour = event.timestamp.hour();
        if hour < 6 || hour > 22 {
            anomaly_score += 10.0;
            reasons.push("unusual_hour".to_string());
        }
        
        // Return anomaly if score exceeds threshold
        if anomaly_score >= self.threshold {
            debug!(
                "Anomaly detected: identity={}, score={}, reasons={:?}",
                event.identity, anomaly_score, reasons
            );
            
            Some(self.create_anomaly_event(event, anomaly_score, reasons))
        } else {
            None
        }
    }
    
    fn create_anomaly_event(
        &self,
        event: &RawEvent,
        score: f64,
        reasons: Vec<String>,
    ) -> AnomalyEvent {
        use crate::proto;
        
        let identity_hash = hash_identity(&event.identity);
        let event_type_id = 0; // Will be set by aggregator
        let severity_num = severity_to_num(&event.severity);
        
        let event_json = serde_json::to_vec(event).unwrap_or_default();
        let compressed_event = zstd::encode_all(&event_json[..], 3).unwrap_or_default();
        
        proto::AnomalyEvent {
            identity_hash: identity_hash.to_vec(),
            event_type_id,
            timestamp: event.timestamp.timestamp() as u64,
            severity: severity_num,
            detection_reason: reasons.join(","),
            anomaly_score: score,
            compressed_event,
            agent_id: "agent-local".to_string(),
        }
    }
}

impl IdentityStats {
    fn new() -> Self {
        Self {
            event_counts: VecDeque::new(),
            event_types: std::collections::HashSet::new(),
            last_seen: chrono::Utc::now(),
        }
    }
    
    fn update(&mut self, event: &RawEvent) {
        self.event_types.insert(event.event_type.clone());
        self.last_seen = event.timestamp;
        
        // Simplified: just track total count in window
        if self.event_counts.len() >= 10 {
            self.event_counts.pop_front();
        }
        self.event_counts.push_back(1);
    }
    
    fn average_count(&self) -> f64 {
        if self.event_counts.is_empty() {
            0.0
        } else {
            self.event_counts.iter().sum::<u32>() as f64 / self.event_counts.len() as f64
        }
    }
    
    fn current_count(&self) -> u32 {
        self.event_counts.iter().sum()
    }
    
    fn has_seen_type(&self, event_type: &str) -> bool {
        self.event_types.contains(event_type)
    }
    
    fn recent_high_severity_count(&self) -> u32 {
        // Simplified: return recent count as proxy
        self.current_count()
    }
}

fn hash_identity(identity: &str) -> [u8; 16] {
    let mut hasher = Hasher::new();
    hasher.update(identity.as_bytes());
    let hash = hasher.finalize();
    let mut result = [0u8; 16];
    result.copy_from_slice(&hash.as_bytes()[..16]);
    result
}

fn severity_to_num(severity: &str) -> u32 {
    match severity.to_lowercase().as_str() {
        "critical" => 5,
        "high" => 4,
        "medium" => 3,
        "low" => 2,
        _ => 1,
    }
}
