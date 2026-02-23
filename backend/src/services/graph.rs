use crate::db::graph as graph_db;
use crate::models::{
    AffectedNode, BlastRadiusResult, CreateEdgeRequest, CreateNodeRequest, EdgeResponse,
    GraphEdge, GraphNode, NodeResponse, NodeSummary, NodeType, RelationshipType,
};
use sqlx::PgPool;
use tracing::{error, info};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct GraphService {
    db: PgPool,
}

impl GraphService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// Create a new node
    pub async fn create_node(&self, req: CreateNodeRequest) -> Result<NodeResponse, GraphError> {
        let metadata = req.metadata.unwrap_or(serde_json::json!({}));

        let node = graph_db::create_node(&self.db, req.node_type, &req.label, metadata)
            .await
            .map_err(|e| GraphError::Database(e.to_string()))?;

        self.to_node_response(node).await
    }

    /// Create a new edge
    pub async fn create_edge(&self, req: CreateEdgeRequest) -> Result<EdgeResponse, GraphError> {
        let metadata = req.metadata.unwrap_or(serde_json::json!({}));

        let edge =
            graph_db::create_edge(&self.db, req.source_id, req.target_id, req.relationship, metadata)
                .await
                .map_err(|e| GraphError::Database(e.to_string()))?;

        self.to_edge_response(edge).await
    }

    /// Get all nodes
    pub async fn list_nodes(&self, limit: i64) -> Result<Vec<NodeResponse>, GraphError> {
        let nodes = graph_db::list_nodes(&self.db, limit)
            .await
            .map_err(|e| GraphError::Database(e.to_string()))?;

        let mut responses = Vec::new();
        for node in nodes {
            responses.push(self.to_node_response(node).await?);
        }

        Ok(responses)
    }

    /// Get all edges
    pub async fn list_edges(&self, limit: i64) -> Result<Vec<EdgeResponse>, GraphError> {
        let edges = graph_db::list_edges(&self.db, limit)
            .await
            .map_err(|e| GraphError::Database(e.to_string()))?;

        let mut responses = Vec::new();
        for edge in edges {
            responses.push(self.to_edge_response(edge).await?);
        }

        Ok(responses)
    }

    /// Get blast radius for a node
    pub async fn get_blast_radius(
        &self,
        node_id: Uuid,
        max_depth: i32,
    ) -> Result<BlastRadiusResult, GraphError> {
        // Get center node
        let center_node = graph_db::get_node_by_id(&self.db, node_id)
            .await
            .map_err(|e| GraphError::Database(e.to_string()))?
            .ok_or(GraphError::NotFound("Node not found".to_string()))?;

        // Get blast radius using recursive CTE
        let affected = graph_db::get_blast_radius(&self.db, node_id, max_depth)
            .await
            .map_err(|e| GraphError::Database(e.to_string()))?;

        let center_response = self.to_node_response(center_node).await?;

        let mut affected_nodes = Vec::new();
        let mut actual_max_depth = 0;

        for (node, depth, path) in affected {
            if node.id == node_id {
                continue; // Skip center node
            }

            actual_max_depth = actual_max_depth.max(depth);

            let node_response = self.to_node_response(node).await?;
            let risk_contribution = node_response.risk_score * (1.0 / depth as f64);

            affected_nodes.push(AffectedNode {
                node: node_response,
                depth,
                path,
                risk_contribution,
            });
        }

        Ok(BlastRadiusResult {
            center_node: center_response,
            affected_nodes,
            total_affected: affected_nodes.len(),
            max_depth: actual_max_depth,
        })
    }

    /// Get or create identity node from event
    pub async fn get_or_create_identity_node(&self, identity: &str) -> Result<GraphNode, GraphError> {
        if let Some(node) = graph_db::get_node_by_label(&self.db, identity)
            .await
            .map_err(|e| GraphError::Database(e.to_string()))?
        {
            return Ok(node);
        }

        graph_db::create_node(
            &self.db,
            NodeType::Identity,
            identity,
            serde_json::json!({"auto_created": true}),
        )
        .await
        .map_err(|e| GraphError::Database(e.to_string()))
    }

    /// Record an event relationship in the graph
    pub async fn record_relationship(
        &self,
        source_identity: &str,
        target_resource: &str,
        relationship: RelationshipType,
    ) -> Result<(), GraphError> {
        // Get or create source node
        let source = self.get_or_create_identity_node(source_identity).await?;

        // Get or create target node
        let target =
            if let Some(node) = graph_db::get_node_by_label(&self.db, target_resource)
                .await
                .map_err(|e| GraphError::Database(e.to_string()))?
            {
                node
            } else {
                graph_db::create_node(
                    &self.db,
                    NodeType::Resource,
                    target_resource,
                    serde_json::json!({"auto_created": true}),
                )
                .await
                .map_err(|e| GraphError::Database(e.to_string()))?
            };

        // Create edge
        graph_db::create_edge(
            &self.db,
            source.id,
            target.id,
            relationship,
            serde_json::json!({}),
        )
        .await
        .map_err(|e| GraphError::Database(e.to_string()))?;

        Ok(())
    }

    /// Convert GraphNode to NodeResponse
    async fn to_node_response(&self, node: GraphNode) -> Result<NodeResponse, GraphError> {
        let outgoing = graph_db::get_edges_from_node(&self.db, node.id)
            .await
            .map_err(|e| GraphError::Database(e.to_string()))?
            .len() as i64;

        let incoming = graph_db::get_edges_to_node(&self.db, node.id)
            .await
            .map_err(|e| GraphError::Database(e.to_string()))?
            .len() as i64;

        Ok(NodeResponse {
            id: node.id,
            node_type: node.node_type.to_string(),
            label: node.label,
            metadata: node.metadata,
            risk_score: node.risk_score,
            outgoing_edges: outgoing,
            incoming_edges: incoming,
        })
    }

    /// Convert GraphEdge to EdgeResponse
    async fn to_edge_response(&self, edge: GraphEdge) -> Result<EdgeResponse, GraphError> {
        let source = graph_db::get_node_by_id(&self.db, edge.source_id)
            .await
            .map_err(|e| GraphError::Database(e.to_string()))?
            .ok_or(GraphError::NotFound("Source node not found".to_string()))?;

        let target = graph_db::get_node_by_id(&self.db, edge.target_id)
            .await
            .map_err(|e| GraphError::Database(e.to_string()))?
            .ok_or(GraphError::NotFound("Target node not found".to_string()))?;

        Ok(EdgeResponse {
            id: edge.id,
            source: NodeSummary {
                id: source.id,
                label: source.label,
                node_type: source.node_type.to_string(),
            },
            target: NodeSummary {
                id: target.id,
                label: target.label,
                node_type: target.node_type.to_string(),
            },
            relationship: edge.relationship.to_string(),
            event_count: edge.event_count,
            last_seen: edge.last_seen,
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum GraphError {
    #[error("Database error: {0}")]
    Database(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Validation error: {0}")]
    Validation(String),
}

impl axum::response::IntoResponse for GraphError {
    fn into_response(self) -> axum::response::Response {
        use axum::http::StatusCode;
        use axum::Json;
        use serde_json::json;

        let (status, message) = match &self {
            GraphError::Database(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Database error"),
            GraphError::NotFound(_) => (StatusCode::NOT_FOUND, "Not found"),
            GraphError::Validation(_) => (StatusCode::BAD_REQUEST, "Validation error"),
        };

        let body = Json(json!({
            "error": message,
            "details": self.to_string()
        }));

        (status, body).into_response()
    }
}
