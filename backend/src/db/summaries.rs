use crate::db::summaries as summaries_db;
use crate::models::Summary;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_summary(
    pool: &PgPool,
    identity: &str,
    event_type: &str,
    window_start: chrono::DateTime<chrono::Utc>,
    window_end: chrono::DateTime<chrono::Utc>,
    count: i32,
    severity_distribution: serde_json::Value,
    metadata_samples: serde_json::Value,
) -> Result<Summary, sqlx::Error> {
    let id = Uuid::new_v4();
    let baseline_score = calculate_baseline_score(count, &severity_distribution);

    sqlx::query_as::<_, Summary>(
        r#"
        INSERT INTO summaries 
        (id, identity, event_type, window_start, window_end, count, baseline_score, severity_distribution, metadata_samples)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        RETURNING *
        "#
    )
    .bind(id)
    .bind(identity)
    .bind(event_type)
    .bind(window_start)
    .bind(window_end)
    .bind(count)
    .bind(baseline_score)
    .bind(severity_distribution)
    .bind(metadata_samples)
    .fetch_one(pool)
    .await
}

pub async fn query_summaries(
    pool: &PgPool,
    query: &crate::models::SummaryQueryRequest,
) -> Result<Vec<Summary>, sqlx::Error> {
    let mut conditions = vec!["1=1".to_string()];
    let mut param_idx = 1;
    
    if query.identity.is_some() {
        conditions.push(format!("identity = ${}", param_idx));
        param_idx += 1;
    }
    if query.event_type.is_some() {
        conditions.push(format!("event_type = ${}", param_idx));
        param_idx += 1;
    }
    if query.window_start.is_some() {
        conditions.push(format!("window_end >= ${}", param_idx));
        param_idx += 1;
    }
    if query.window_end.is_some() {
        conditions.push(format!("window_start <= ${}", param_idx));
        param_idx += 1;
    }
    if query.min_count.is_some() {
        conditions.push(format!("count >= ${}", param_idx));
        param_idx += 1;
    }
    
    let limit_idx = param_idx;
    
    let sql = format!(
        "SELECT * FROM summaries WHERE {} ORDER BY window_start DESC LIMIT ${}",
        conditions.join(" AND "),
        limit_idx
    );
    
    let limit = query.limit.unwrap_or(100);
    
    let mut q = sqlx::query_as::<_, Summary>(&sql);
    
    if let Some(identity) = &query.identity {
        q = q.bind(identity);
    }
    if let Some(event_type) = &query.event_type {
        q = q.bind(event_type);
    }
    if let Some(window_start) = query.window_start {
        q = q.bind(window_start);
    }
    if let Some(window_end) = query.window_end {
        q = q.bind(window_end);
    }
    if let Some(min_count) = query.min_count {
        q = q.bind(min_count);
    }
    
    q.bind(limit).fetch_all(pool).await
}

pub async fn get_summaries_for_compression(
    pool: &PgPool,
    window_start: chrono::DateTime<chrono::Utc>,
    window_end: chrono::DateTime<chrono::Utc>,
) -> Result<Vec<Summary>, sqlx::Error> {
    sqlx::query_as::<_, Summary>(
        r#"
        SELECT * FROM summaries
        WHERE window_start >= $1 AND window_end <= $2
        AND baseline_score > 0.5
        ORDER BY baseline_score DESC
        "#
    )
    .bind(window_start)
    .bind(window_end)
    .fetch_all(pool)
    .await
}

fn calculate_baseline_score(count: i32, severity_dist: &serde_json::Value) -> f64 {
    let base_score = (count as f64 / 100.0).min(1.0);
    
    // Weight by severity
    let severity_weight = if let Some(critical) = severity_dist.get("critical") {
        critical.as_i64().unwrap_or(0) as f64 * 0.5
    } else {
        0.0
    };
    
    let high_weight = if let Some(high) = severity_dist.get("high") {
        high.as_i64().unwrap_or(0) as f64 * 0.3
    } else {
        0.0
    };
    
    (base_score + severity_weight + high_weight).min(100.0)
}

pub async fn get_summarization_stats(pool: &PgPool) -> Result<(i64, i64), sqlx::Error> {
    let raw_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM raw_events")
        .fetch_one(pool)
        .await?;
    
    let summary_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM summaries")
        .fetch_one(pool)
        .await?;
    
    Ok((raw_count.0, summary_count.0))
}

pub async fn get_top_identities(pool: &PgPool, limit: i64) -> Result<Vec<(String, i64)>, sqlx::Error> {
    sqlx::query_as::<_, (String, i64)>(
        r#"
        SELECT identity, SUM(count) as total
        FROM summaries
        GROUP BY identity
        ORDER BY total DESC
        LIMIT $1
        "#
    )
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn get_top_event_types(pool: &PgPool, limit: i64) -> Result<Vec<(String, i64)>, sqlx::Error> {
    sqlx::query_as::<_, (String, i64)>(
        r#"
        SELECT event_type, SUM(count) as total
        FROM summaries
        GROUP BY event_type
        ORDER BY total DESC
        LIMIT $1
        "#
    )
    .bind(limit)
    .fetch_all(pool)
    .await
}
