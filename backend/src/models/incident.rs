use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// AI-compressed incident
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Incident {
    pub id: Uuid,
    pub identities_involved: Vec<String>,
    pub attack_pattern: String,
    pub risk_score: f64,
    pub status: IncidentStatus,
    pub summary_ids: Vec<Uuid>,
    pub correlated_events: serde_json::Value,
    pub detected_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
pub enum IncidentStatus {
    Open,
    Investigating,
    Resolved,
    Closed,
}

impl std::fmt::Display for IncidentStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IncidentStatus::Open => write!(f, "open"),
            IncidentStatus::Investigating => write!(f, "investigating"),
            IncidentStatus::Resolved => write!(f, "resolved"),
            IncidentStatus::Closed => write!(f, "closed"),
        }
    }
}

/// Request to query incidents
#[derive(Debug, Clone, Deserialize)]
pub struct IncidentQueryRequest {
    pub status: Option<IncidentStatus>,
    pub min_risk_score: Option<f64>,
    pub identity: Option<String>,
    pub attack_pattern: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Request to update incident status
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateIncidentRequest {
    pub status: IncidentStatus,
    pub resolution_notes: Option<String>,
}

/// Incident response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncidentResponse {
    pub id: Uuid,
    pub identities_involved: Vec<String>,
    pub attack_pattern: String,
    pub risk_score: f64,
    pub status: String,
    pub correlated_events: serde_json::Value,
    pub detected_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
}

impl From<Incident> for IncidentResponse {
    fn from(incident: Incident) -> Self {
        Self {
            id: incident.id,
            identities_involved: incident.identities_involved,
            attack_pattern: incident.attack_pattern,
            risk_score: incident.risk_score,
            status: incident.status.to_string(),
            correlated_events: incident.correlated_events,
            detected_at: incident.detected_at,
            resolved_at: incident.resolved_at,
        }
    }
}

/// Risk level based on score
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RiskLevel {
    Critical,
    High,
    Medium,
    Low,
}

impl RiskLevel {
    pub fn from_score(score: f64) -> Self {
        match score {
            s if s >= 90.0 => RiskLevel::Critical,
            s if s >= 70.0 => RiskLevel::High,
            s if s >= 40.0 => RiskLevel::Medium,
            _ => RiskLevel::Low,
        }
    }
}

/// Incident statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncidentStats {
    pub total_incidents: i64,
    pub open_incidents: i64,
    pub critical_count: i64,
    pub high_count: i64,
    pub medium_count: i64,
    pub low_count: i64,
    pub avg_risk_score: f64,
    pub top_attack_patterns: Vec<AttackPatternCount>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttackPatternCount {
    pub pattern: String,
    pub count: i64,
}
