use crate::db::incidents as incidents_db;
use crate::db::summaries as summaries_db;
use crate::models::{Incident, IncidentStatus, RiskLevel};
use chrono::{DateTime, Duration, Utc};
use sqlx::PgPool;
use std::collections::{HashMap, HashSet};
use tokio::time::interval;
use tracing::{error, info};
use uuid::Uuid;

/// AI Event Compression Service
/// Correlates summarized events into incidents using rule-based correlation
#[derive(Debug, Clone)]
pub struct CompressionService {
    db: PgPool,
    correlation_threshold: f64,
}

impl CompressionService {
    pub fn new(db: PgPool) -> Self {
        let service = Self {
            db: db.clone(),
            correlation_threshold: 0.7,
        };

        // Start background correlation task
        service.start_correlation_task();

        service
    }

    /// Start background task to correlate events into incidents
    fn start_correlation_task(&self) {
        let db = self.db.clone();
        let threshold = self.correlation_threshold;

        tokio::spawn(async move {
            let mut interval = interval(tokio::time::Duration::from_secs(300)); // Run every 5 minutes

            loop {
                interval.tick().await;

                let window_end = Utc::now();
                let window_start = window_end - Duration::minutes(5);

                info!(
                    "Running event correlation for window {} to {}",
                    window_start, window_end
                );

                // Fetch summaries that need correlation
                match summaries_db::get_summaries_for_compression(&db, window_start, window_end)
                    .await
                {
                    Ok(summaries) => {
                        if summaries.is_empty() {
                            continue;
                        }

                        info!("Correlating {} summaries", summaries.len());

                        // Group by identity for correlation
                        let by_identity: HashMap<_, Vec<_>> = summaries.iter().fold(
                            HashMap::new(),
                            |mut acc, summary| {
                                acc.entry(summary.identity.clone())
                                    .or_default()
                                    .push(summary);
                                acc
                            },
                        );

                        // Look for attack patterns
                        for (identity, identity_summaries) in by_identity {
                            // Check for brute force pattern
                            if let Some(incident) =
                                detect_brute_force(&identity, &identity_summaries)
                            {
                                if let Err(e) = incidents_db::create_incident(
                                    &db,
                                    incident.identities_involved,
                                    &incident.attack_pattern,
                                    incident.risk_score,
                                    incident.summary_ids,
                                    incident.correlated_events,
                                )
                                .await
                                {
                                    error!("Failed to create brute force incident: {}", e);
                                } else {
                                    info!("Created brute force incident for {}", identity);
                                }
                            }

                            // Check for lateral movement pattern
                            if let Some(incident) =
                                detect_lateral_movement(&identity, &identity_summaries)
                            {
                                if let Err(e) = incidents_db::create_incident(
                                    &db,
                                    incident.identities_involved,
                                    &incident.attack_pattern,
                                    incident.risk_score,
                                    incident.summary_ids,
                                    incident.correlated_events,
                                )
                                .await
                                {
                                    error!("Failed to create lateral movement incident: {}", e);
                                } else {
                                    info!("Created lateral movement incident for {}", identity);
                                }
                            }

                            // Check for privilege escalation pattern
                            if let Some(incident) =
                                detect_privilege_escalation(&identity, &identity_summaries)
                            {
                                if let Err(e) = incidents_db::create_incident(
                                    &db,
                                    incident.identities_involved,
                                    &incident.attack_pattern,
                                    incident.risk_score,
                                    incident.summary_ids,
                                    incident.correlated_events,
                                )
                                .await
                                {
                                    error!("Failed to create privilege escalation incident: {}", e);
                                } else {
                                    info!("Created privilege escalation incident for {}", identity);
                                }
                            }
                        }
                    }
                    Err(e) => {
                        error!("Failed to fetch summaries for correlation: {}", e);
                    }
                }
            }
        });
    }

    /// Manually trigger correlation for a time window
    pub async fn correlate_window(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Vec<Incident>, sqlx::Error> {
        // This is a simplified version for manual triggering
        let summaries = summaries_db::get_summaries_for_compression(&self.db, start, end).await?;
        let mut incidents = Vec::new();

        // Group by identity
        let by_identity: HashMap<_, Vec<_>> =
            summaries
                .iter()
                .fold(HashMap::new(), |mut acc, summary| {
                    acc.entry(summary.identity.clone())
                        .or_default()
                        .push(summary);
                    acc
                });

        for (identity, identity_summaries) in by_identity {
            // Check various patterns
            if let Some(partial) = detect_brute_force(&identity, &identity_summaries) {
                let incident = incidents_db::create_incident(
                    &self.db,
                    partial.identities_involved,
                    &partial.attack_pattern,
                    partial.risk_score,
                    partial.summary_ids,
                    partial.correlated_events,
                )
                .await?;
                incidents.push(incident);
            }
        }

        Ok(incidents)
    }

    /// Get recent high-risk incidents
    pub async fn get_high_risk_incidents(&self, limit: i64) -> Result<Vec<Incident>, sqlx::Error> {
        incidents_db::get_recent_high_risk(&self.db, 70.0, limit).await
    }
}

/// Partial incident for pattern detection
struct PartialIncident {
    identities_involved: Vec<String>,
    attack_pattern: String,
    risk_score: f64,
    summary_ids: Vec<Uuid>,
    correlated_events: serde_json::Value,
}

/// Detect brute force attack pattern
fn detect_brute_force(
    identity: &str,
    summaries: &[crate::models::Summary],
) -> Option<PartialIncident> {
    let auth_failures: Vec<_> = summaries
        .iter()
        .filter(|s| s.event_type.contains("auth") && s.event_type.contains("fail"))
        .collect();

    if auth_failures.is_empty() {
        return None;
    }

    let total_failures: i32 = auth_failures.iter().map(|s| s.count).sum();

    // Threshold: more than 10 auth failures in the window
    if total_failures < 10 {
        return None;
    }

    let summary_ids: Vec<_> = auth_failures.iter().map(|s| s.id).collect();
    let event_types: Vec<_> = auth_failures
        .iter()
        .map(|s| s.event_type.clone())
        .collect();

    let risk_score = (total_failures as f64 * 5.0).min(100.0);

    Some(PartialIncident {
        identities_involved: vec![identity.to_string()],
        attack_pattern: "brute_force_attempt".to_string(),
        risk_score,
        summary_ids,
        correlated_events: serde_json::json!({
            "event_types": event_types,
            "total_failures": total_failures,
            "detection_method": "threshold_correlation"
        }),
    })
}

/// Detect lateral movement pattern
fn detect_lateral_movement(
    identity: &str,
    summaries: &[crate::models::Summary],
) -> Option<PartialIncident> {
    let access_events: Vec<_> = summaries
        .iter()
        .filter(|s| {
            s.event_type.contains("access")
                || s.event_type.contains("connect")
                || s.event_type.contains("login")
        })
        .collect();

    if access_events.len() < 3 {
        return None;
    }

    let unique_event_types: HashSet<_> =
        access_events.iter().map(|s| &s.event_type).collect();

    // Lateral movement: accessing multiple different resources
    if unique_event_types.len() < 3 {
        return None;
    }

    let summary_ids: Vec<_> = access_events.iter().map(|s| s.id).collect();
    let total_count: i32 = access_events.iter().map(|s| s.count).sum();

    let risk_score =
        (total_count as f64 * 3.0 + unique_event_types.len() as f64 * 10.0).min(100.0);

    Some(PartialIncident {
        identities_involved: vec![identity.to_string()],
        attack_pattern: "potential_lateral_movement".to_string(),
        risk_score,
        summary_ids,
        correlated_events: serde_json::json!({
            "unique_event_types": unique_event_types.len(),
            "total_access_events": total_count,
            "detection_method": "diversity_correlation"
        }),
    })
}

/// Detect privilege escalation pattern
fn detect_privilege_escalation(
    identity: &str,
    summaries: &[crate::models::Summary],
) -> Option<PartialIncident> {
    let escalation_events: Vec<_> = summaries
        .iter()
        .filter(|s| {
            s.event_type.contains("privilege")
                || s.event_type.contains("escalation")
                || s.event_type.contains("sudo")
                || s.event_type.contains("admin")
        })
        .collect();

    if escalation_events.is_empty() {
        return None;
    }

    let total_events: i32 = escalation_events.iter().map(|s| s.count).sum();

    if total_events < 2 {
        return None;
    }

    let summary_ids: Vec<_> = escalation_events.iter().map(|s| s.id).collect();
    let event_types: Vec<_> = escalation_events
        .iter()
        .map(|s| s.event_type.clone())
        .collect();

    let risk_score = (total_events as f64 * 10.0).min(100.0);

    Some(PartialIncident {
        identities_involved: vec![identity.to_string()],
        attack_pattern: "privilege_escalation".to_string(),
        risk_score,
        summary_ids,
        correlated_events: serde_json::json!({
            "event_types": event_types,
            "total_escalation_events": total_events,
            "detection_method": "pattern_matching"
        }),
    })
}
