use crate::models::{Incident, IncidentResponse};
use axum::extract::ws::{Message, WebSocket};
use futures::stream::StreamExt;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use tracing::{error, info, warn};
use uuid::Uuid;

/// Real-time updates service using WebSockets and broadcast channels
#[derive(Debug, Clone)]
pub struct RealtimeService {
    /// Broadcast channel for new incidents
    incident_tx: broadcast::Sender<RealtimeMessage>,
    /// Connected WebSocket clients
    clients: Arc<RwLock<HashMap<Uuid, broadcast::Sender<RealtimeMessage>>>>,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(tag = "type", content = "data")]
pub enum RealtimeMessage {
    NewIncident(IncidentResponse),
    RiskScoreUpdate { identity: String, score: f64 },
    EventRate { events_per_second: f64 },
    SystemStatus { status: String },
    Ping,
}

impl Default for RealtimeService {
    fn default() -> Self {
        Self::new()
    }
}

impl RealtimeService {
    pub fn new() -> Self {
        let (incident_tx, _) = broadcast::channel(1000);

        Self {
            incident_tx,
            clients: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Broadcast a new incident to all connected clients
    pub fn broadcast_incident(&self, incident: Incident) {
        let response: IncidentResponse = incident.into();
        let msg = RealtimeMessage::NewIncident(response);

        let _ = self.incident_tx.send(msg);
    }

    /// Broadcast risk score update
    pub fn broadcast_risk_update(&self, identity: String, score: f64) {
        let msg = RealtimeMessage::RiskScoreUpdate { identity, score };
        let _ = self.incident_tx.send(msg);
    }

    /// Broadcast event rate
    pub fn broadcast_event_rate(&self, events_per_second: f64) {
        let msg = RealtimeMessage::EventRate { events_per_second };
        let _ = self.incident_tx.send(msg);
    }

    /// Get subscriber for broadcast channel
    pub fn subscribe(&self) -> broadcast::Receiver<RealtimeMessage> {
        self.incident_tx.subscribe()
    }

    /// Register a new WebSocket client
    pub async fn register_client(&self, client_id: Uuid) -> broadcast::Receiver<RealtimeMessage> {
        let rx = self.incident_tx.subscribe();

        let mut clients = self.clients.write().await;
        clients.insert(client_id, self.incident_tx.clone());

        info!("Registered WebSocket client: {}", client_id);
        rx
    }

    /// Unregister a WebSocket client
    pub async fn unregister_client(&self, client_id: Uuid) {
        let mut clients = self.clients.write().await;
        clients.remove(&client_id);

        info!("Unregistered WebSocket client: {}", client_id);
    }

    /// Get active client count
    pub async fn client_count(&self) -> usize {
        self.clients.read().await.len()
    }
}

impl Default for RealtimeService {
    fn default() -> Self {
        Self::new()
    }
}

/// Handle a WebSocket connection
pub async fn handle_socket(socket: WebSocket, realtime: RealtimeService) {
    let client_id = Uuid::new_v4();
    let mut rx = realtime.register_client(client_id).await;

    let (mut sender, mut receiver) = socket.split();

    // Spawn task to receive messages from client (mostly pings)
    let recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                Message::Text(text) => {
                    // Handle client commands
                    if text == "ping" {
                        // Will be handled by the send task
                    }
                }
                Message::Close(_) => {
                    break;
                }
                _ => {}
            }
        }
    });

    // Spawn task to send messages to client
    let send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            let json = serde_json::to_string(&msg).unwrap_or_default();

            if sender.send(Message::Text(json)).await.is_err() {
                break;
            }
        }
    });

    // Wait for either task to complete
    tokio::select! {
        _ = recv_task => {},
        _ = send_task => {},
    }

    realtime.unregister_client(client_id).await;
    info!("WebSocket connection closed for client: {}", client_id);
}
