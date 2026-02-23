pub mod compression;
pub mod graph;
pub mod ingestion;
pub mod realtime;
pub mod summarization;

use sqlx::PgPool;

#[derive(Debug, Clone)]
pub struct ServiceState {
    pub db: PgPool,
}

impl ServiceState {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}
