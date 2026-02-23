use crate::models::{GraphEdge, GraphNode, NodeType, RelationshipType};
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_node(
    pool: &PgPool,
    node_type: NodeType,
    label: &str,
    metadata: serde_json::Value,
) -> Result<GraphNode, sqlx::Error> {
    let id = Uuid::new_v4();
    let now = Utc::now();

    sqlx::query_as::<_, GraphNode>(
        r#"
        INSERT INTO nodes (id, node_type, label, metadata, risk_score, created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING *
        "#
    )
    .bind(id)
    .bind(node_type)
    .bind(label)
    .bind(metadata)
    .bind(0.0)
    .bind(now)
    .bind(now)
    .fetch_one(pool)
    .await
}

pub async fn get_node_by_id(pool: &PgPool, id: Uuid) -> Result<Option<GraphNode>, sqlx::Error> {
    sqlx::query_as::<_, GraphNode>("SELECT * FROM nodes WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn get_node_by_label(pool: &PgPool, label: &str) -> Result<Option<GraphNode>, sqlx::Error> {
    sqlx::query_as::<_, GraphNode>("SELECT * FROM nodes WHERE label = $1")
        .bind(label)
        .fetch_optional(pool)
        .await
}

pub async fn list_nodes(pool: &PgPool, limit: i64) -> Result<Vec<GraphNode>, sqlx::Error> {
    sqlx::query_as::<_, GraphNode>(
        "SELECT * FROM nodes ORDER BY created_at DESC LIMIT $1"
    )
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn list_nodes_by_type(
    pool: &PgPool,
    node_type: NodeType,
    limit: i64,
) -> Result<Vec<GraphNode>, sqlx::Error> {
    sqlx::query_as::<_, GraphNode>(
        "SELECT * FROM nodes WHERE node_type = $1 ORDER BY created_at DESC LIMIT $2"
    )
    .bind(node_type)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn create_edge(
    pool: &PgPool,
    source_id: Uuid,
    target_id: Uuid,
    relationship: RelationshipType,
    metadata: serde_json::Value,
) -> Result<GraphEdge, sqlx::Error> {
    let id = Uuid::new_v4();
    let now = Utc::now();

    sqlx::query_as::<_, GraphEdge>(
        r#"
        INSERT INTO edges (id, source_id, target_id, relationship, metadata, first_seen, last_seen, event_count)
        VALUES ($1, $2, $3, $4, $5, $6, $7, 1)
        ON CONFLICT (source_id, target_id, relationship) DO UPDATE
        SET last_seen = $7, event_count = edges.event_count + 1
        RETURNING *
        "#
    )
    .bind(id)
    .bind(source_id)
    .bind(target_id)
    .bind(relationship)
    .bind(metadata)
    .bind(now)
    .bind(now)
    .fetch_one(pool)
    .await
}

pub async fn list_edges(pool: &PgPool, limit: i64) -> Result<Vec<GraphEdge>, sqlx::Error> {
    sqlx::query_as::<_, GraphEdge>(
        "SELECT * FROM edges ORDER BY last_seen DESC LIMIT $1"
    )
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn get_edges_from_node(
    pool: &PgPool,
    node_id: Uuid,
) -> Result<Vec<GraphEdge>, sqlx::Error> {
    sqlx::query_as::<_, GraphEdge>(
        "SELECT * FROM edges WHERE source_id = $1 ORDER BY last_seen DESC"
    )
    .bind(node_id)
    .fetch_all(pool)
    .await
}

pub async fn get_edges_to_node(
    pool: &PgPool,
    node_id: Uuid,
) -> Result<Vec<GraphEdge>, sqlx::Error> {
    sqlx::query_as::<_, GraphEdge>(
        "SELECT * FROM edges WHERE target_id = $1 ORDER BY last_seen DESC"
    )
    .bind(node_id)
    .fetch_all(pool)
    .await
}

/// Blast radius row from database query
#[derive(sqlx::FromRow)]
struct BlastRadiusRow {
    id: Uuid,
    node_type: NodeType,
    label: String,
    metadata: serde_json::Value,
    risk_score: f64,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
    depth: i32,
    path: Vec<String>,
}

/// Get blast radius using recursive CTE
pub async fn get_blast_radius(
    pool: &PgPool,
    start_node_id: Uuid,
    max_depth: i32,
) -> Result<Vec<(GraphNode, i32, Vec<String>)>, sqlx::Error> {
    // This query uses a recursive CTE to traverse the graph
    let rows = sqlx::query_as::<_, BlastRadiusRow>(
        r#"
        WITH RECURSIVE blast_radius AS (
            -- Base case: start node
            SELECT n.*, 0 as depth, ARRAY[n.label] as path
            FROM nodes n
            WHERE n.id = $1
            
            UNION
            
            -- Recursive case: traverse outgoing edges
            SELECT n.*, br.depth + 1, array_append(br.path, n.label)
            FROM blast_radius br
            JOIN edges e ON e.source_id = br.id
            JOIN nodes n ON n.id = e.target_id
            WHERE br.depth < $2
            AND n.id <> ALL(br.path)
            
            UNION
            
            -- Recursive case: traverse incoming edges
            SELECT n.*, br.depth + 1, array_append(br.path, n.label)
            FROM blast_radius br
            JOIN edges e ON e.target_id = br.id
            JOIN nodes n ON n.id = e.source_id
            WHERE br.depth < $2
            AND n.id <> ALL(br.path)
        )
        SELECT DISTINCT ON (id) *, depth, path FROM blast_radius
        ORDER BY id, depth
        "#
    )
    .bind(start_node_id)
    .bind(max_depth)
    .fetch_all(pool)
    .await?;
    
    let results = rows.into_iter()
        .map(|row| {
            let node = GraphNode {
                id: row.id,
                node_type: row.node_type,
                label: row.label,
                metadata: row.metadata,
                risk_score: row.risk_score,
                created_at: row.created_at,
                updated_at: row.updated_at,
            };
            (node, row.depth, row.path)
        })
        .collect();
    
    Ok(results)
}

pub async fn update_node_risk_score(
    pool: &PgPool,
    node_id: Uuid,
    risk_score: f64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE nodes SET risk_score = $1, updated_at = $2 WHERE id = $3"
    )
    .bind(risk_score)
    .bind(Utc::now())
    .bind(node_id)
    .execute(pool)
    .await?;
    
    Ok(())
}

pub async fn get_graph_stats(pool: &PgPool) -> Result<serde_json::Value, sqlx::Error> {
    let stats: serde_json::Value = sqlx::query_scalar(
        r#"
        SELECT json_build_object(
            'total_nodes', (SELECT COUNT(*) FROM nodes),
            'total_edges', (SELECT COUNT(*) FROM edges),
            'nodes_by_type', COALESCE((
                SELECT json_agg(json_build_object('node_type', node_type, 'count', cnt))
                FROM (SELECT node_type::text, COUNT(*) as cnt FROM nodes GROUP BY node_type) sub
            ), '[]'::json),
            'edges_by_relationship', COALESCE((
                SELECT json_agg(json_build_object('relationship', relationship, 'count', cnt))
                FROM (SELECT relationship::text, COUNT(*) as cnt FROM edges GROUP BY relationship) sub
            ), '[]'::json)
        )
        "#
    )
    .fetch_one(pool)
    .await?;
    
    Ok(stats)
}
