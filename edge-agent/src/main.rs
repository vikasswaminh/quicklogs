use anyhow::Result;
use clap::Parser;
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{info, warn};

mod aggregator;
mod buffer;
mod config;
mod detector;
mod protocol;
mod sender;

use crate::aggregator::WindowAggregator;
use crate::buffer::LocalBuffer;
use crate::config::AgentConfig;
use crate::detector::AnomalyDetector;
use crate::sender::CloudSender;

/// EdgeAI Telemetry Agent
/// 
/// Runs on client servers to aggregate events locally
/// and send only summaries to the cloud (99% data reduction)
#[derive(Parser)]
#[command(name = "edgeai-agent")]
#[command(about = "Edge-first telemetry agent with 99% data reduction")]
struct Cli {
    /// Config file path
    #[arg(short, long, default_value = "/etc/edgeai/agent.toml")]
    config: String,
    
    /// Cloud server address
    #[arg(short, long)]
    server: Option<String>,
    
    /// Agent identifier
    #[arg(short, long)]
    agent_id: Option<String>,
    
    /// Test mode: read events from file
    #[arg(long)]
    test_file: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter("edgeai_agent=info")
        .init();

    info!("Starting EdgeAI Telemetry Agent v{}", env!("CARGO_PKG_VERSION"));

    let cli = Cli::parse();
    
    // Load configuration
    let config = if std::path::Path::new(&cli.config).exists() {
        AgentConfig::from_file(&cli.config)?
    } else {
        AgentConfig::default()
    };
    
    // Override with CLI args
    let config = Arc::new(config);
    
    // Initialize components
    let aggregator = WindowAggregator::new(
        config.window_seconds,
        config.max_window_events,
    );
    
    let detector = AnomalyDetector::new(
        config.anomaly_threshold,
        config.baseline_window_size,
    );
    
    let buffer = LocalBuffer::new(&config.buffer_db_path).await?;
    
    let sender = CloudSender::new(
        &config.cloud_endpoint,
        &config.agent_id,
    ).await?;

    // Create channels for component communication
    let (event_tx, event_rx) = mpsc::channel(10000);
    let (summary_tx, summary_rx) = mpsc::channel(1000);
    let (anomaly_tx, anomaly_rx) = mpsc::channel(100);

    info!("Agent initialized: {}", config.agent_id);
    info!("Cloud endpoint: {}", config.cloud_endpoint);
    info!("Aggregation window: {}s", config.window_seconds);

    // Spawn tasks
    let aggregator_handle = tokio::spawn(run_aggregator(
        event_rx,
        summary_tx,
        anomaly_tx,
        aggregator,
        detector,
    ));
    
    let sender_handle = tokio::spawn(run_sender(
        summary_rx,
        anomaly_rx,
        sender,
        buffer.clone(),
    ));

    // Run event source (test file or production source)
    if let Some(test_file) = cli.test_file {
        info!("Running in test mode with file: {}", test_file);
        run_test_mode(event_tx, &test_file).await?;
    } else {
        info!("Running in production mode");
        run_production_mode(event_tx).await?;
    }

    // Wait for completion
    let _ = aggregator_handle.await?;
    let _ = sender_handle.await?;

    Ok(())
}

async fn run_aggregator(
    mut event_rx: mpsc::Receiver<RawEvent>,
    summary_tx: mpsc::Sender<proto::EventSummary>,
    anomaly_tx: mpsc::Sender<proto::AnomalyEvent>,
    mut aggregator: WindowAggregator,
    mut detector: AnomalyDetector,
) -> Result<()> {
    info!("Aggregator started");
    
    while let Some(event) = event_rx.recv().await {
        // Check for anomaly before aggregation
        if let Some(anomaly) = detector.check(&event) {
            if anomaly_tx.send(anomaly).await.is_err() {
                warn!("Anomaly channel closed");
                break;
            }
        }
        
        // Add to window
        if let Some(summary) = aggregator.add_event(event) {
            // Window flushed, send summary
            if summary_tx.send(summary).await.is_err() {
                warn!("Summary channel closed");
                break;
            }
        }
    }
    
    Ok(())
}

async fn run_sender(
    mut summary_rx: mpsc::Receiver<proto::EventSummary>,
    mut anomaly_rx: mpsc::Receiver<proto::AnomalyEvent>,
    mut sender: CloudSender,
    buffer: LocalBuffer,
) -> Result<()> {
    use tokio::time::{interval, Duration};
    
    info!("Sender started");
    
    let mut batch = Vec::new();
    let mut batch_timer = interval(Duration::from_secs(5));
    const BATCH_SIZE: usize = 100;
    
    loop {
        tokio::select! {
            Some(summary) = summary_rx.recv() => {
                batch.push(summary);
                if batch.len() >= BATCH_SIZE {
                    if let Err(e) = sender.send_batch(&batch, &[]).await {
                        warn!("Failed to send batch, buffering: {}", e);
                        buffer.store_batch(&batch).await?;
                    }
                    batch.clear();
                }
            }
            Some(anomaly) = anomaly_rx.recv() => {
                if let Err(e) = sender.send_anomaly(&anomaly).await {
                    warn!("Failed to send anomaly, buffering: {}", e);
                    buffer.store_anomaly(&anomaly).await?;
                }
            }
            _ = batch_timer.tick() => {
                if !batch.is_empty() {
                    if let Err(e) = sender.send_batch(&batch, &[]).await {
                        warn!("Failed to send periodic batch, buffering: {}", e);
                        buffer.store_batch(&batch).await?;
                    }
                    batch.clear();
                }
                
                // Retry buffered data
                if let Ok(buffered) = buffer.retrieve_pending().await {
                    for (summaries, anomalies) in buffered {
                        if sender.send_batch(&summaries, &anomalies).await.is_ok() {
                            buffer.mark_sent(&summaries, &anomalies).await?;
                        }
                    }
                }
            }
        }
    }
}

async fn run_test_mode(
    event_tx: mpsc::Sender<RawEvent>,
    file_path: &str,
) -> Result<()> {
    use tokio::fs::File;
    use tokio::io::{AsyncBufReadExt, BufReader};
    
    let file = File::open(file_path).await?;
    let reader = BufReader::new(file);
    let mut lines = reader.lines();
    
    let mut count = 0;
    while let Some(line) = lines.next_line().await? {
        if let Ok(event) = serde_json::from_str::<RawEvent>(&line) {
            if event_tx.send(event).await.is_err() {
                break;
            }
            count += 1;
            
            // Small delay to simulate real traffic
            if count % 100 == 0 {
                tokio::time::sleep(tokio::time::Duration::from_millis(1)).await;
            }
        }
    }
    
    info!("Test mode completed: {} events sent", count);
    
    // Keep running to allow flushing
    tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;
    
    Ok(())
}

async fn run_production_mode(_event_tx: mpsc::Sender<RawEvent>) -> Result<()> {
    // TODO: Implement syslog, file tail, or API server mode
    info!("Production mode not yet implemented, use --test-file");
    tokio::time::sleep(tokio::time::Duration::from_secs(3600)).await;
    Ok(())
}

// Internal event representation (before aggregation)
#[derive(Debug, Clone, serde::Deserialize)]
pub struct RawEvent {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub identity: String,
    pub event_type: String,
    pub severity: String,
    pub metadata: serde_json::Value,
}

// Proto module (generated from protobuf)
pub mod proto {
    tonic::include_proto!("telemetry");
}
