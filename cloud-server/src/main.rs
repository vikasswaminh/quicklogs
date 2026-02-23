use axum::{
    routing::{get, post},
    Router,
};
use sqlx::postgres::PgPoolOptions;
use std::net::SocketAddr;
use tonic::transport::Server as TonicServer;
use tracing::{info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod api;
mod auth;
mod alerting;
mod audit;
mod grpc;
mod models;
mod storage;
mod correlation;

use crate::grpc::TelemetryGrpcService;
use crate::auth::AuthService;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "edgeai_cloud=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    info!("Starting EdgeAI Cloud Server v{}", env!("CARGO_PKG_VERSION"));

    // Load configuration
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://edgeai:edgeai@localhost/edgeai".to_string());
    
    let http_port = std::env::var("HTTP_PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse::<u16>()?;
    
    let grpc_port = std::env::var("GRPC_PORT")
        .unwrap_or_else(|_| "50051".to_string())
        .parse::<u16>()?;

    // Initialize database
    let db_pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(std::time::Duration::from_secs(5))
        .connect(&database_url)
        .await?;

    info!("Database connected");
    
    // Run migrations
    sqlx::migrate!("../migrations").run(&db_pool).await?;
    info!("Migrations completed");

    // Initialize storage
    let summary_store = storage::SummaryStore::new(db_pool.clone());
    let incident_store = storage::IncidentStore::new(db_pool.clone());
    
    // Initialize correlation engine
    let correlator = correlation::CorrelationEngine::new(
        db_pool.clone(),
        incident_store.clone(),
    );

    // Initialize auth service
    let auth_service = AuthService::new(db_pool.clone());

    // Start gRPC server (in background)
    let grpc_service = TelemetryGrpcService::new(
        summary_store.clone(),
        correlator.clone(),
    );
    
    let grpc_addr = SocketAddr::from(([0, 0, 0, 0], grpc_port));
    let grpc_handle = tokio::spawn(async move {
        info!("gRPC server starting on {}", grpc_addr);
        
        if let Err(e) = TonicServer::builder()
            .add_service(grpc_service.into_service())
            .serve(grpc_addr)
            .await
        {
            warn!("gRPC server error: {}", e);
        }
    });

    // Create shared state
    let app_state = api::AppState {
        summary_store: summary_store.clone(),
        incident_store: incident_store.clone(),
        correlator: correlator.clone(),
        db: db_pool.clone(),
    };

    // Build HTTP API routes
    let app = Router::new()
        // Health checks
        .route("/health", get(api::health::health_check))
        .route("/ready", get(api::health::readiness_check))
        // Dashboard API
        .route("/api/v1/dashboard/metrics", get(api::dashboard::get_metrics))
        .route("/api/v1/dashboard/summaries", get(api::dashboard::get_summaries))
        .route("/api/v1/dashboard/incidents", get(api::dashboard::get_incidents))
        // Incidents
        .route("/api/v1/incidents", get(api::incidents::list_incidents))
        .route("/api/v1/incidents/:id", get(api::incidents::get_incident))
        // Graph
        .route("/api/v1/graph/nodes", get(api::graph::list_nodes))
        .route("/api/v1/graph/edges", get(api::graph::list_edges))
        .route("/api/v1/graph/blast-radius/:id", get(api::graph::blast_radius))
        // Merge auth routes
        .merge(api::auth::routes())
        // Merge alerting routes
        .merge(api::alerting::routes())
        // Merge audit routes
        .merge(api::audit::routes())
        // Layer: Auth middleware (applied to protected routes)
        .layer(axum::middleware::from_fn_with_state(
            auth_service.clone(),
            auth::optional_auth_middleware,
        ))
        // Layer: CORS
        .layer(tower_http::cors::CorsLayer::permissive())
        // Layer: Compression
        .layer(tower_http::compression::CompressionLayer::new())
        // Layer: Request ID tracing
        .layer(tower_http::trace::TraceLayer::new_for_http())
        // State
        .with_state(app_state);

    let http_addr = SocketAddr::from(([0, 0, 0, 0], http_port));
    info!("HTTP server starting on {}", http_addr);

    let listener = tokio::net::TcpListener::bind(http_addr).await?;
    
    // Run both servers
    tokio::select! {
        result = axum::serve(listener, app) => {
            if let Err(e) = result {
                warn!("HTTP server error: {}", e);
            }
        }
        _ = grpc_handle => {
            warn!("gRPC server finished");
        }
    }

    Ok(())
}
