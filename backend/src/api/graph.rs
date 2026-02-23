use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::api::{ApiResponse, AppState};
use crate::models::{CreateEdgeRequest, CreateNodeRequest};
use crate::services::graph::GraphError;

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub limit: Option<i64>,
}

/// List all nodes
pub async fn list_nodes(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Json<ApiResponse<Vec<crate::models::NodeResponse>>> {
    let limit = query.limit.unwrap_or(100);

    match state.graph.list_nodes(limit).await {
        Ok(nodes) => Json(ApiResponse::success(nodes)),
        Err(GraphError::Database(e)) => Json(ApiResponse::error(format!("Database error: {}", e))),
        Err(e) => Json(ApiResponse::error(e.to_string())),
    }
}

/// Create a new node
pub async fn create_node(
    State(state): State<AppState>,
    Json(request): Json<CreateNodeRequest>,
) -> Result<Json<ApiResponse<crate::models::NodeResponse>>, GraphError> {
    let node = state.graph.create_node(request).await?;
    Ok(Json(ApiResponse::success(node)))
}

/// List all edges
pub async fn list_edges(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Json<ApiResponse<Vec<crate::models::EdgeResponse>>> {
    let limit = query.limit.unwrap_or(100);

    match state.graph.list_edges(limit).await {
        Ok(edges) => Json(ApiResponse::success(edges)),
        Err(GraphError::Database(e)) => Json(ApiResponse::error(format!("Database error: {}", e))),
        Err(e) => Json(ApiResponse::error(e.to_string())),
    }
}

/// Create a new edge
pub async fn create_edge(
    State(state): State<AppState>,
    Json(request): Json<CreateEdgeRequest>,
) -> Result<Json<ApiResponse<crate::models::EdgeResponse>>, GraphError> {
    let edge = state.graph.create_edge(request).await?;
    Ok(Json(ApiResponse::success(edge)))
}

#[derive(Debug, Deserialize)]
pub struct BlastRadiusQuery {
    pub max_depth: Option<i32>,
}

/// Get blast radius for a node
pub async fn blast_radius(
    State(state): State<AppState>,
    Path(node_id): Path<Uuid>,
    Query(query): Query<BlastRadiusQuery>,
) -> Result<Json<ApiResponse<crate::models::BlastRadiusResult>>, GraphError> {
    let max_depth = query.max_depth.unwrap_or(3);
    let result = state.graph.get_blast_radius(node_id, max_depth).await?;
    Ok(Json(ApiResponse::success(result)))
}
