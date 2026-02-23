use sqlx::PgPool;

pub mod events;
pub mod graph;
pub mod incidents;
pub mod summaries;
pub mod users;

#[derive(Debug, Clone)]
pub struct DbPool {
    pub inner: PgPool,
}

impl DbPool {
    pub fn new(pool: PgPool) -> Self {
        Self { inner: pool }
    }
}

impl std::ops::Deref for DbPool {
    type Target = PgPool;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}
