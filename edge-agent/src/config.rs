use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    /// Unique agent identifier
    #[serde(default = "default_agent_id")]
    pub agent_id: String,
    
    /// Cloud server endpoint (gRPC)
    #[serde(default = "default_endpoint")]
    pub cloud_endpoint: String,
    
    /// Aggregation window in seconds
    #[serde(default = "default_window")]
    pub window_seconds: u64,
    
    /// Maximum events per window before forced flush
    #[serde(default = "default_max_events")]
    pub max_window_events: usize,
    
    /// Anomaly detection threshold (0-100)
    #[serde(default = "default_threshold")]
    pub anomaly_threshold: f64,
    
    /// Baseline learning window size
    #[serde(default = "default_baseline")]
    pub baseline_window_size: usize,
    
    /// Local SQLite buffer path
    #[serde(default = "default_buffer_path")]
    pub buffer_db_path: String,
    
    /// Compression level (1-22)
    #[serde(default = "default_compression")]
    pub compression_level: i32,
    
    /// Heartbeat interval seconds
    #[serde(default = "default_heartbeat")]
    pub heartbeat_interval: u64,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            agent_id: default_agent_id(),
            cloud_endpoint: default_endpoint(),
            window_seconds: default_window(),
            max_window_events: default_max_events(),
            anomaly_threshold: default_threshold(),
            baseline_window_size: default_baseline(),
            buffer_db_path: default_buffer_path(),
            compression_level: default_compression(),
            heartbeat_interval: default_heartbeat(),
        }
    }
}

impl AgentConfig {
    pub fn from_file<P: AsRef<Path>>(path: P) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: AgentConfig = toml::from_str(&content)?;
        Ok(config)
    }
    
    pub fn save_to_file<P: AsRef<Path>>(&self, path: P) -> anyhow::Result<()> {
        let content = toml::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }
}

fn default_agent_id() -> String {
    format!("agent-{}", uuid::Uuid::new_v4())
}

fn default_endpoint() -> String {
    "http://localhost:50051".to_string()
}

fn default_window() -> u64 {
    60 // 60 seconds
}

fn default_max_events() -> usize {
    10000
}

fn default_threshold() -> f64 {
    70.0
}

fn default_baseline() -> usize {
    1000
}

fn default_buffer_path() -> String {
    "/var/lib/edgeai/buffer.db".to_string()
}

fn default_compression() -> i32 {
    3 // Fast compression
}

fn default_heartbeat() -> u64 {
    30
}

// Need to add uuid and toml to Cargo.toml
use uuid;
