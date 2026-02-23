use crate::correlation::CorrelationEngine;
use crate::proto::telemetry_service_server::{TelemetryService, TelemetryServiceServer};
use crate::proto::{AnomalyEvent, EdgeHeartbeat, ServerResponse, SummaryBatch};
use crate::storage::SummaryStore;
use std::pin::Pin;
use tokio::sync::mpsc;
use tokio_stream::{Stream, StreamExt};
use tonic::{Request, Response, Status, Streaming};
use tracing::{debug, error, info, warn};

pub mod proto {
    tonic::include_proto!("telemetry");
}

#[derive(Debug, Clone)]
pub struct TelemetryGrpcService {
    summary_store: SummaryStore,
    correlator: CorrelationEngine,
}

impl TelemetryGrpcService {
    pub fn new(summary_store: SummaryStore, correlator: CorrelationEngine) -> Self {
        Self {
            summary_store,
            correlator,
        }
    }
    
    pub fn into_service(self) -> TelemetryServiceServer<Self> {
        TelemetryServiceServer::new(self)
    }
}

#[tonic::async_trait]
impl TelemetryService for TelemetryGrpcService {
    type StreamSummariesStream = Pin<Box<dyn Stream<Item = Result<ServerResponse, Status>> + Send>>;
    
    async fn stream_summaries(
        &self,
        request: Request<Streaming<SummaryBatch>>,
    ) -> Result<Response<Self::StreamSummariesStream>, Status> {
        let mut stream = request.into_inner();
        let summary_store = self.summary_store.clone();
        let correlator = self.correlator.clone();
        
        let (tx, rx) = mpsc::channel(10);
        
        tokio::spawn(async move {
            while let Some(batch) = stream.next().await {
                match batch {
                    Ok(batch) => {
                        debug!(
                            "Received batch from {}: {} summaries, {} anomalies",
                            batch.agent_id,
                            batch.summaries.len(),
                            batch.anomalies.len()
                        );
                        
                        // Store summaries
                        for summary in &batch.summaries {
                            if let Err(e) = summary_store.store_summary(summary).await {
                                warn!("Failed to store summary: {}", e);
                            }
                        }
                        
                        // Process anomalies through correlation engine
                        for anomaly in &batch.anomalies {
                            if let Err(e) = correlator.process_anomaly(anomaly).await {
                                warn!("Failed to process anomaly: {}", e);
                            }
                        }
                        
                        // Send acknowledgment
                        let response = ServerResponse {
                            accepted: true,
                            message: "Batch processed".to_string(),
                            new_window_seconds: 0, // No config update
                            new_anomaly_threshold: 0.0,
                            model_update: vec![],
                        };
                        
                        if tx.send(Ok(response)).await.is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        error!("Stream error: {}", e);
                        break;
                    }
                }
            }
        });
        
        let output_stream = tokio_stream::wrappers::ReceiverStream::new(rx);
        Ok(Response::new(Box::pin(output_stream)))
    }
    
    async fn upload_anomaly(
        &self,
        request: Request<AnomalyEvent>,
    ) -> Result<Response<ServerResponse>, Status> {
        let anomaly = request.into_inner();
        
        debug!("Received anomaly: score={}", anomaly.anomaly_score);
        
        // Process through correlation engine
        if let Err(e) = self.correlator.process_anomaly(&anomaly).await {
            warn!("Failed to process anomaly: {}", e);
            return Ok(Response::new(ServerResponse {
                accepted: false,
                message: format!("Error: {}", e),
                new_window_seconds: 0,
                new_anomaly_threshold: 0.0,
                model_update: vec![],
            }));
        }
        
        Ok(Response::new(ServerResponse {
            accepted: true,
            message: "Anomaly processed".to_string(),
            new_window_seconds: 0,
            new_anomaly_threshold: 0.0,
            model_update: vec![],
        }))
    }
    
    type HeartbeatStream = Pin<Box<dyn Stream<Item = Result<ServerResponse, Status>> + Send>>;
    
    async fn heartbeat(
        &self,
        request: Request<Streaming<EdgeHeartbeat>>,
    ) -> Result<Response<Self::HeartbeatStream>, Status> {
        let mut stream = request.into_inner();
        let (tx, rx) = mpsc::channel(10);
        
        tokio::spawn(async move {
            while let Some(heartbeat) = stream.next().await {
                match heartbeat {
                    Ok(hb) => {
                        debug!(
                            "Heartbeat from {}: {} events aggregated",
                            hb.agent_id, hb.events_aggregated
                        );
                        
                        // Send config response (could be updated based on server state)
                        let response = ServerResponse {
                            accepted: true,
                            message: "OK".to_string(),
                            new_window_seconds: 0,
                            new_anomaly_threshold: 0.0,
                            model_update: vec![],
                        };
                        
                        if tx.send(Ok(response)).await.is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        warn!("Heartbeat error: {}", e);
                        break;
                    }
                }
            }
        });
        
        let output_stream = tokio_stream::wrappers::ReceiverStream::new(rx);
        Ok(Response::new(Box::pin(output_stream)))
    }
}
