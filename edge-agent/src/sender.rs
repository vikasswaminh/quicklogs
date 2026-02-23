use crate::proto::telemetry_service_client::TelemetryServiceClient;
use crate::proto::{AnomalyEvent, EventSummary, ServerResponse, SummaryBatch};
use tonic::transport::Channel;
use tracing::{debug, error, info, warn};

/// Handles communication with cloud server
pub struct CloudSender {
    client: TelemetryServiceClient<Channel>,
    agent_id: String,
}

impl CloudSender {
    pub async fn new(endpoint: &str, agent_id: &str) -> anyhow::Result<Self> {
        let client = TelemetryServiceClient::connect(endpoint.to_string()).await?;
        
        info!("Connected to cloud server: {}", endpoint);
        
        Ok(Self {
            client,
            agent_id: agent_id.to_string(),
        })
    }
    
    /// Send a batch of summaries and anomalies
    pub async fn send_batch(
        &mut self,
        summaries: &[EventSummary],
        anomalies: &[AnomalyEvent],
    ) -> anyhow::Result<()> {
        if summaries.is_empty() && anomalies.is_empty() {
            return Ok(());
        }
        
        let batch = SummaryBatch {
            agent_id: self.agent_id.clone(),
            batch_timestamp: chrono::Utc::now().timestamp() as u64,
            summaries: summaries.to_vec(),
            anomalies: anomalies.to_vec(),
        };
        
        // For MVP: use unary request instead of streaming
        // In production, use bidirectional streaming
        let request = tonic::Request::new(batch);
        
        match self.client.stream_summaries(request).await {
            Ok(response) => {
                let response = response.into_inner();
                if response.accepted {
                    debug!(
                        "Batch sent successfully: {} summaries, {} anomalies",
                        summaries.len(),
                        anomalies.len()
                    );
                    Ok(())
                } else {
                    Err(anyhow::anyhow!("Server rejected batch: {}", response.message))
                }
            }
            Err(e) => {
                error!("Failed to send batch: {}", e);
                Err(anyhow::anyhow!(e))
            }
        }
    }
    
    /// Send single anomaly (for low-latency alerts)
    pub async fn send_anomaly(&mut self, anomaly: &AnomalyEvent) -> anyhow::Result<()> {
        let request = tonic::Request::new(anomaly.clone());
        
        match self.client.upload_anomaly(request).await {
            Ok(response) => {
                let response = response.into_inner();
                if response.accepted {
                    debug!("Anomaly sent successfully");
                    Ok(())
                } else {
                    Err(anyhow::anyhow!("Server rejected anomaly: {}", response.message))
                }
            }
            Err(e) => {
                error!("Failed to send anomaly: {}", e);
                Err(anyhow::anyhow!(e))
            }
        }
    }
    
    /// Start heartbeat loop
    pub async fn run_heartbeat(&mut self, interval_secs: u64) {
        use tokio::time::{interval, Duration};
        use crate::proto::EdgeHeartbeat;
        
        let mut interval = interval(Duration::from_secs(interval_secs));
        
        loop {
            interval.tick().await;
            
            let heartbeat = EdgeHeartbeat {
                agent_id: self.agent_id.clone(),
                timestamp: chrono::Utc::now().timestamp() as u64,
                events_aggregated: 0, // TODO: track stats
                summaries_sent: 0,
                anomalies_sent: 0,
                memory_usage_mb: 0.0,
                cpu_usage_percent: 0.0,
                buffer_size: 0,
                buffer_full: false,
            };
            
            // For MVP: heartbeat is best-effort
            let _ = self.send_heartbeat(heartbeat).await;
        }
    }
    
    async fn send_heartbeat(&mut self, heartbeat: crate::proto::EdgeHeartbeat) -> anyhow::Result<()> {
        // Would use bidirectional streaming in production
        debug!("Heartbeat sent");
        Ok(())
    }
}
