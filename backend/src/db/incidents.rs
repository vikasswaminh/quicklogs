use crate::models::{Incident, IncidentQueryRequest, IncidentStatus};
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_incident(
    pool: &PgPool,
    identities_involved: Vec<String>,
    attack_pattern: &str,
    risk_score: f64,
    summary_ids: Vec<Uuid>,
    correlated_events: serde_json::Value,
) -> Result<Incident, sqlx::Error> {
    let id = Uuid::new_v4();
    let detected_at = Utc::now();

    sqlx::query_as::<_, Incident>(
        r#"
        INSERT INTO incidents 
        (id, identities_involved, attack_pattern, risk_score, status, summary_ids, correlated_events, detected_at, created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        RETURNING *
        "#
    )
    .bind(id)
    .bind(identities_involved)
    .bind(attack_pattern)
    .bind(risk_score)
    .bind(IncidentStatus::Open)
    .bind(summary_ids)
    .bind(correlated_events)
    .bind(detected_at)
    .bind(detected_at)
    .bind(detected_at)
    .fetch_one(pool)
    .await
}

pub async fn query_incidents(
    pool: &PgPool,
    query: &IncidentQueryRequest,
) -> Result<Vec<Incident>, sqlx::Error> {
    let mut conditions = vec!["1=1".to_string()];
    let mut param_idx = 1;
    
    if query.status.is_some() {
        conditions.push(format!("status = ${}", param_idx));
        param_idx += 1;
    }
    if query.min_risk_score.is_some() {
        conditions.push(format!("risk_score >= ${}", param_idx));
        param_idx += 1;
    }
    if query.identity.is_some() {
        conditions.push(format!("${} = ANY(identities_involved)", param_idx));
        param_idx += 1;
    }
    if query.attack_pattern.is_some() {
        conditions.push(format!("attack_pattern ILIKE ${}", param_idx));
        param_idx += 1;
    }
    
    let limit_idx = param_idx;
    let offset_idx = param_idx + 1;
    
    let sql = format!(
        "SELECT * FROM incidents WHERE {} ORDER BY risk_score DESC, detected_at DESC LIMIT ${} OFFSET ${}",
        conditions.join(" AND "),
        limit_idx,
        offset_idx
    );
    
    let limit = query.limit.unwrap_or(50);
    let offset = query.offset.unwrap_or(0);
    
    let mut q = sqlx::query_as::<_, Incident>(&sql);
    
    if let Some(status) = &query.status {
        q = q.bind(status);
    }
    if let Some(min_risk) = query.min_risk_score {
        q = q.bind(min_risk);
    }
    if let Some(identity) = &query.identity {
        q = q.bind(identity);
    }
    if let Some(pattern) = &query.attack_pattern {
        q = q.bind(format!("%{}%", pattern));
    }
    
    q.bind(limit).bind(offset).fetch_all(pool).await
}

pub async fn get_incident_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<Incident>, sqlx::Error> {
    sqlx::query_as::<_, Incident>(
        r#"
        SELECT * FROM incidents WHERE id = $1
        "#
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}

pub async fn update_incident_status(
    pool: &PgPool,
    id: Uuid,
    status: IncidentStatus,
    resolution_notes: Option<&str>,
) -> Result<Incident, sqlx::Error> {
    let resolved_at = if matches!(status, IncidentStatus::Resolved | IncidentStatus::Closed) {
        Some(Utc::now())
    } else {
        None
    };

    // Note: resolution_notes column would need to be added to schema
    let _notes = resolution_notes;

    sqlx::query_as::<_, Incident>(
        r#"
        UPDATE incidents
        SET status = $1, resolved_at = $2, updated_at = $3
        WHERE id = $4
        RETURNING *
        "#
    )
    .bind(status)
    .bind(resolved_at)
    .bind(Utc::now())
    .bind(id)
    .fetch_one(pool)
    .await
}

pub async fn get_incident_stats(pool: &PgPool) -> Result<serde_json::Value, sqlx::Error> {
    let stats: serde_json::Value = sqlx::query_scalar(
        r#"
        SELECT json_build_object(
            'total_incidents', COUNT(*),
            'open_incidents', COUNT(*) FILTER (WHERE status = 'open'),
            'critical_count', COUNT(*) FILTER (WHERE risk_score >= 90),
            'high_count', COUNT(*) FILTER (WHERE risk_score >= 70 AND risk_score < 90),
            'medium_count', COUNT(*) FILTER (WHERE risk_score >= 40 AND risk_score < 70),
            'low_count', COUNT(*) FILTER (WHERE risk_score < 40),
            'avg_risk_score', COALESCE(AVG(risk_score), 0)
        )
        FROM incidents
        "#
    )
    .fetch_one(pool)
    .await?;
    
    Ok(stats)
}

pub async fn get_top_attack_patterns(pool: &PgPool, limit: i64) -> Result<Vec<(String, i64)>, sqlx::Error> {
    sqlx::query_as::<_, (String, i64)>(
        r#"
        SELECT attack_pattern, COUNT(*) as count
        FROM incidents
        GROUP BY attack_pattern
        ORDER BY count DESC
        LIMIT $1
        "#
    )
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn get_recent_high_risk(
    pool: &PgPool,
    min_risk: f64,
    limit: i64,
) -> Result<Vec<Incident>, sqlx::Error> {
    sqlx::query_as::<_, Incident>(
        r#"
        SELECT * FROM incidents
        WHERE risk_score >= $1 AND status = 'open'
        ORDER BY detected_at DESC
        LIMIT $2
        "#
    )
    .bind(min_risk)
    .bind(limit)
    .fetch_all(pool)
    .await
}
