use axum::extract::{State, WebSocketUpgrade};
use axum::response::IntoResponse;

use crate::api::AppState;
use crate::services::realtime::handle_socket;

/// WebSocket handler for real-time updates
pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state.realtime))
}
