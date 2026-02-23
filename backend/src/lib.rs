//! EdgeAI Telemetry - SIEM with AI Event Compression
//! 
//! This crate provides a high-performance security event management system
//! with edge summarization, AI-powered event compression, and graph-based telemetry.

pub mod api;
pub mod auth;
pub mod config;
pub mod db;
pub mod middleware;
pub mod models;
pub mod services;

pub use config::AppConfig;

use std::sync::OnceLock;

/// Application version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Build information
pub fn build_info() -> &'static str {
    static INFO: OnceLock<String> = OnceLock::new();
    INFO.get_or_init(|| {
        format!(
            "EdgeAI Telemetry v{} (built {})",
            VERSION,
            env!("CARGO_PKG_BUILD_DATE", "unknown")
        )
    })
}

/// Health check status
#[derive(Debug, Clone, serde::Serialize)]
pub struct HealthStatus {
    pub version: String,
    pub uptime_seconds: u64,
    pub database_connected: bool,
}
