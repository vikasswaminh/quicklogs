use axum::{
    routing::{get, post},
    Router,
};
use sqlx::postgres::PgPoolOptions;
use std::net::SocketAddr;
use tracing::{info, Level};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod api;
mod auth;
mod config;
mod db;
mod middleware;
mod models;
mod services;

use crate::config::AppConfig;
use crate::middleware::logging::logging_layer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "edgeai_telemetry=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    info!("Starting EdgeAI Telemetry MVP...");

    // Load configuration
    let config = AppConfig::from_env()?;
    info!("Configuration loaded successfully");

    // Initialize database pool
    let db_pool = PgPoolOptions::new()
        .max_connections(config.database.max_connections)
        .acquire_timeout(std::time::Duration::from_secs(5))
        .connect(&config.database.url)
        .await?;

    // Run migrations - Note: migrations should be in the migrations folder at project root
    // or managed externally. We'll skip automatic migration for now.
    // sqlx::migrate!("./migrations").run(&db_pool).await?;
    info!("Database pool initialized");

    // Initialize services
    let ingestion_service = services::ingestion::IngestionService::new(db_pool.clone());
    let summarization_service = services::summarization::SummarizationService::new(db_pool.clone());
    let compression_service = services::compression::CompressionService::new(db_pool.clone());
    let graph_service = services::graph::GraphService::new(db_pool.clone());
    let realtime_service = services::realtime::RealtimeService::new();

    // Build application routes
    let app = Router::new()
        // Health checks (including Kubernetes probes)
        .route("/api/v1/health", get(api::health::health_check))
        .route("/health", get(api::health::health_check))
        .route("/ready", get(api::health::readiness_check))
        .route("/live", get(api::health::liveness_check))
        // Event ingestion
        .route("/api/v1/events", post(api::events::ingest_event))
        .route("/api/v1/batch", post(api::events::ingest_batch))
        // Incidents
        .route("/api/v1/incidents", get(api::incidents::list_incidents))
        .route("/api/v1/incidents/:id", get(api::incidents::get_incident))
        // Graph
        .route("/api/v1/graph/nodes", get(api::graph::list_nodes).post(api::graph::create_node))
        .route("/api/v1/graph/edges", get(api::graph::list_edges).post(api::graph::create_edge))
        .route("/api/v1/graph/blast-radius/:node_id", get(api::graph::blast_radius))
        // Real-time WebSocket
        .route("/ws", get(api::websocket::websocket_handler))
        // Auth
        .route("/api/v1/auth/login", post(api::auth::login))
        .route("/api/v1/auth/register", post(api::auth::register))
        // Dashboard
        .route("/api/v1/dashboard/metrics", get(api::dashboard::get_metrics))
        .route("/api/v1/dashboard/summary", get(api::dashboard::get_summary))
        // Add middleware
        .layer(logging_layer())
        .layer(tower_http::cors::CorsLayer::permissive())
        .layer(tower_http::compression::CompressionLayer::new())
        // State
        .with_state(api::AppState {
            db: db_pool,
            ingestion: ingestion_service,
            summarization: summarization_service,
            compression: compression_service,
            graph: graph_service,
            realtime: realtime_service,
            config: config.clone(),
        });

    let addr = SocketAddr::from(([0, 0, 0, 0], config.server.port));
    info!("Server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
