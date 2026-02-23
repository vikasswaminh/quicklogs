use axum::{extract::State, Json};
use serde::Serialize;
use validator::Validate;

use crate::api::{ApiResponse, AppState};
use crate::auth::{self, AuthError};
use crate::db::users as users_db;
use crate::models::{LoginRequest, LoginResponse, RegisterRequest, UserResponse};

/// Login endpoint
pub async fn login(
    State(state): State<AppState>,
    Json(request): Json<LoginRequest>,
) -> Result<Json<ApiResponse<LoginResponse>>, AuthError> {
    // Validate request
    if let Err(e) = request.validate() {
        return Err(AuthError::Validation(e.to_string()));
    }

    // Find user
    let user = users_db::get_user_by_email(&state.db, &request.email)
        .await
        .map_err(|e| AuthError::Database(e.to_string()))?
        .ok_or(AuthError::InvalidCredentials)?;

    // Verify password
    if !users_db::verify_password(&request.password, &user.password_hash)? {
        return Err(AuthError::InvalidCredentials);
    }

    // Update last login
    let _ = users_db::update_last_login(&state.db, user.id).await;

    // Generate JWT
    let token = auth::generate_token(&user, &state.config.jwt.secret)?;

    Ok(Json(ApiResponse::success(LoginResponse {
        token,
        user: user.into(),
    })))
}

/// Register endpoint (admin only in production)
pub async fn register(
    State(state): State<AppState>,
    Json(request): Json<RegisterRequest>,
) -> Result<Json<ApiResponse<UserResponse>>, AuthError> {
    // Validate request
    if let Err(e) = request.validate() {
        return Err(AuthError::Validation(e.to_string()));
    }

    // Check if user exists
    if users_db::get_user_by_email(&state.db, &request.email)
        .await
        .map_err(|e| AuthError::Database(e.to_string()))?
        .is_some()
    {
        return Err(AuthError::UserExists);
    }

    // Create user
    let role = request.role.unwrap_or(crate::models::UserRole::Analyst);
    let user = users_db::create_user(&state.db, &request.email, &request.password, role)
        .await
        .map_err(|e| AuthError::Database(e.to_string()))?;

    Ok(Json(ApiResponse::success(user.into())))
}
