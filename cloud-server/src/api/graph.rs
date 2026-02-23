use axum::{
    extract::{Path, State},
    Json,
};
use serde::Serialize;
use uuid::Uuid;

use super::{ApiResponse, AppState};

#[derive(Debug, Serialize)]
pub struct GraphNode {
    pub id: String,
    pub label: String,
    pub node_type: String,
    pub risk_score: f64,
}

#[derive(Debug, Serialize)]
pub struct GraphEdge {
    pub id: String,
    pub source: String,
    pub target: String,
    pub relationship: String,
}

pub async fn list_nodes(State(state): State<AppState>) -> Json<ApiResponse<Vec<GraphNode>>> {
    // Query nodes from database
    let rows: Vec<(Uuid, String, String, f64)> = match sqlx::query_as(
        "SELECT id, label, node_type::text, risk_score FROM nodes LIMIT 100"
    )
    .fetch_all(&state.db)
    .await {
        Ok(r) => r,
        Err(e) => return Json(ApiResponse::error(format!("DB error: {}", e))),
    };
    
    let nodes: Vec<GraphNode> = rows.into_iter().map(|(id, label, node_type, risk)| GraphNode {
        id: id.to_string(),
        label,
        node_type,
        risk_score: risk,
    }).collect();
    
    Json(ApiResponse::success(nodes))
}

pub async fn list_edges(State(state): State<AppState>) -> Json<ApiResponse<Vec<GraphEdge>>> {
    let rows: Vec<(Uuid, Uuid, Uuid, String)> = match sqlx::query_as(
        "SELECT id, source_id, target_id, relationship::text FROM edges LIMIT 200"
    )
    .fetch_all(&state.db)
    .await {
        Ok(r) => r,
        Err(e) => return Json(ApiResponse::error(format!("DB error: {}", e))),
    };
    
    let edges: Vec<GraphEdge> = rows.into_iter().map(|(id, src, tgt, rel)| GraphEdge {
        id: id.to_string(),
        source: src.to_string(),
        target: tgt.to_string(),
        relationship: rel,
    }).collect();
    
    Json(ApiResponse::success(edges))
}

pub async fn blast_radius(
    State(state): State<AppState>,
    Path(node_id): Path<Uuid>,
) -> Json<ApiResponse<BlastRadiusResult>> {
    // Simplified blast radius for MVP
    // Returns the node and directly connected nodes
    
    let node: Option<(Uuid, String, String, f64)> = match sqlx::query_as(
        "SELECT id, label, node_type::text, risk_score FROM nodes WHERE id = $1"
    )
    .bind(node_id)
    .fetch_optional(&state.db)
    .await {
        Ok(r) => r,
        Err(e) => return Json(ApiResponse::error(format!("DB error: {}", e))),
    };
    
    let node = match node {
        Some(n) => n,
        None => return Json(ApiResponse::error("Node not found")),
    };
    
    // Get connected nodes
    let connected: Vec<(Uuid, String, String, f64)> = match sqlx::query_as(
        r#"
        SELECT n.id, n.label, n.node_type::text, n.risk_score
        FROM edges e
        JOIN nodes n ON n.id = e.target_id
        WHERE e.source_id = $1
        UNION
        SELECT n.id, n.label, n.node_type::text, n.risk_score
        FROM edges e
        JOIN nodes n ON n.id = e.source_id
        WHERE e.target_id = $1
        LIMIT 20
        "#
    )
    .bind(node_id)
    .fetch_all(&state.db)
    .await {
        Ok(r) => r,
        Err(e) => return Json(ApiResponse::error(format!("DB error: {}", e))),
    };
    
    let affected: Vec<AffectedNode> = connected.into_iter().map(|(id, label, node_type, risk)| AffectedNode {
        node: GraphNode {
            id: id.to_string(),
            label,
            node_type,
            risk_score: risk,
        },
        depth: 1,
        path: vec![node.1.clone()],
    }).collect();
    
    Json(ApiResponse::success(BlastRadiusResult {
        center_node: GraphNode {
            id: node.0.to_string(),
            label: node.1,
            node_type: node.2,
            risk_score: node.3,
        },
        affected_nodes: affected,
        total_affected: affected.len(),
        max_depth: 1,
    }))
}

#[derive(Debug, Serialize)]
pub struct BlastRadiusResult {
    pub center_node: GraphNode,
    pub affected_nodes: Vec<AffectedNode>,
    pub total_affected: usize,
    pub max_depth: i32,
}

#[derive(Debug, Serialize)]
pub struct AffectedNode {
    pub node: GraphNode,
    pub depth: i32,
    pub path: Vec<String>,
}
