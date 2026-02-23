use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Graph node representing an identity or resource
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct GraphNode {
    pub id: Uuid,
    pub node_type: NodeType,
    pub label: String,
    pub metadata: serde_json::Value,
    pub risk_score: f64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
pub enum NodeType {
    Identity,
    Resource,
    Service,
    Network,
    Device,
}

impl std::fmt::Display for NodeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NodeType::Identity => write!(f, "identity"),
            NodeType::Resource => write!(f, "resource"),
            NodeType::Service => write!(f, "service"),
            NodeType::Network => write!(f, "network"),
            NodeType::Device => write!(f, "device"),
        }
    }
}

/// Graph edge representing relationships between nodes
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct GraphEdge {
    pub id: Uuid,
    pub source_id: Uuid,
    pub target_id: Uuid,
    pub relationship: RelationshipType,
    pub metadata: serde_json::Value,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub event_count: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(rename_all = "snake_case")]
pub enum RelationshipType {
    Accessed,
    Modified,
    Created,
    Deleted,
    Connected,
    Authenticated,
    Escalated,
}

impl std::fmt::Display for RelationshipType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RelationshipType::Accessed => write!(f, "accessed"),
            RelationshipType::Modified => write!(f, "modified"),
            RelationshipType::Created => write!(f, "created"),
            RelationshipType::Deleted => write!(f, "deleted"),
            RelationshipType::Connected => write!(f, "connected"),
            RelationshipType::Authenticated => write!(f, "authenticated"),
            RelationshipType::Escalated => write!(f, "escalated"),
        }
    }
}

/// Request to create a node
#[derive(Debug, Clone, Deserialize)]
pub struct CreateNodeRequest {
    pub node_type: NodeType,
    pub label: String,
    pub metadata: Option<serde_json::Value>,
}

/// Request to create an edge
#[derive(Debug, Clone, Deserialize)]
pub struct CreateEdgeRequest {
    pub source_id: Uuid,
    pub target_id: Uuid,
    pub relationship: RelationshipType,
    pub metadata: Option<serde_json::Value>,
}

/// Node response with related edges count
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeResponse {
    pub id: Uuid,
    pub node_type: String,
    pub label: String,
    pub metadata: serde_json::Value,
    pub risk_score: f64,
    pub outgoing_edges: i64,
    pub incoming_edges: i64,
}

/// Edge response with node details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdgeResponse {
    pub id: Uuid,
    pub source: NodeSummary,
    pub target: NodeSummary,
    pub relationship: String,
    pub event_count: i64,
    pub last_seen: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeSummary {
    pub id: Uuid,
    pub label: String,
    pub node_type: String,
}

/// Blast radius analysis result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlastRadiusResult {
    pub center_node: NodeResponse,
    pub affected_nodes: Vec<AffectedNode>,
    pub total_affected: usize,
    pub max_depth: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AffectedNode {
    pub node: NodeResponse,
    pub depth: i32,
    pub path: Vec<String>,
    pub risk_contribution: f64,
}

/// Graph statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphStats {
    pub total_nodes: i64,
    pub total_edges: i64,
    pub nodes_by_type: Vec<NodeTypeCount>,
    pub edges_by_relationship: Vec<RelationshipCount>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeTypeCount {
    pub node_type: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationshipCount {
    pub relationship: String,
    pub count: i64,
}
