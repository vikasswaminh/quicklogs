use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};

use crate::api::AppState;
use crate::auth::{self, AuthError};
use crate::models::AuthenticatedUser;

/// Authentication middleware
pub async fn auth_middleware(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, AuthError> {
    // Extract Authorization header
    let auth_header = request
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok());

    let token = auth_header
        .and_then(auth::extract_token)
        .ok_or(AuthError::Unauthorized)?;

    // Validate token
    let claims = auth::validate_token(token, &state.config.jwt.secret)?;

    // Add user to request extensions
    let user = AuthenticatedUser {
        id: claims.sub,
        email: claims.email,
        role: claims.role,
    };

    request.extensions_mut().insert(user);

    Ok(next.run(request).await)
}
