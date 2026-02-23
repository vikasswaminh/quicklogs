use crate::models::{IngestEventRequest, RawEvent};
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn insert_event(
    pool: &PgPool,
    event: &IngestEventRequest,
) -> Result<RawEvent, sqlx::Error> {
    let id = Uuid::new_v4();
    let timestamp = event.timestamp.unwrap_or_else(Utc::now);
    let metadata = event.metadata.clone().unwrap_or(serde_json::json!({}));

    sqlx::query_as::<_, RawEvent>(
        r#"
        INSERT INTO raw_events (id, timestamp, source, identity, event_type, severity, metadata)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(timestamp)
    .bind(&event.source)
    .bind(&event.identity)
    .bind(&event.event_type)
    .bind(&event.severity)
    .bind(metadata)
    .fetch_one(pool)
    .await
}

pub async fn insert_events_batch(
    pool: &PgPool,
    events: &[IngestEventRequest],
) -> Result<Vec<RawEvent>, sqlx::Error> {
    let mut results = Vec::with_capacity(events.len());

    // Note: For production, use COPY or unnest for better performance
    for event in events {
        let result = insert_event(pool, event).await?;
        results.push(result);
    }

    Ok(results)
}

pub async fn get_recent_events(pool: &PgPool, limit: i64) -> Result<Vec<RawEvent>, sqlx::Error> {
    sqlx::query_as::<_, RawEvent>(
        r#"
        SELECT * FROM raw_events
        ORDER BY timestamp DESC
        LIMIT $1
        "#,
    )
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn get_events_by_identity(
    pool: &PgPool,
    identity: &str,
    limit: i64,
) -> Result<Vec<RawEvent>, sqlx::Error> {
    sqlx::query_as::<_, RawEvent>(
        r#"
        SELECT * FROM raw_events
        WHERE identity = $1
        ORDER BY timestamp DESC
        LIMIT $2
        "#,
    )
    .bind(identity)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn count_events_in_window(
    pool: &PgPool,
    start: chrono::DateTime<chrono::Utc>,
    end: chrono::DateTime<chrono::Utc>,
) -> Result<i64, sqlx::Error> {
    let count: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM raw_events
        WHERE timestamp >= $1 AND timestamp < $2
        "#,
    )
    .bind(start)
    .bind(end)
    .fetch_one(pool)
    .await?;

    Ok(count.0)
}

pub async fn cleanup_old_events(pool: &PgPool, retention_days: i32) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"
        DELETE FROM raw_events
        WHERE timestamp < NOW() - INTERVAL '1 day' * $1
        "#,
    )
    .bind(retention_days)
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}
