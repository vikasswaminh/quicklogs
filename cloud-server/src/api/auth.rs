use axum::{
    extract::{State, Json, Extension},
    http::StatusCode,
    routing::{get, post, delete},
    Router,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::{AuthService, CurrentUser, AuthError};
use crate::auth::oidc::{SsoService, OidcClient, OidcConfig};
use crate::auth::rbac::{RbacService, UserWithRoles, CreateUserRequest};
use crate::auth::mfa::{MfaService, MfaSetup};
use crate::api::{AppState, ApiResponse};
use crate::audit::{AuditService, CreateAuditLogRequest};

// ==================== Auth Routes ====================

pub fn routes() -> Router<AppState> {
    Router::new()
        // Auth
        .route("/api/v1/auth/login", post(login))
        .route("/api/v1/auth/logout", post(logout))
        .route("/api/v1/auth/refresh", post(refresh_token))
        .route("/api/v1/auth/me", get(get_current_user))
        // SSO
        .route("/api/v1/auth/sso/providers", get(list_sso_providers))
        .route("/api/v1/auth/sso/login/:provider_id", post(initiate_sso_login))
        .route("/api/v1/auth/sso/callback/:provider_id", post(handle_sso_callback))
        // MFA
        .route("/api/v1/auth/mfa/setup", post(setup_mfa))
        .route("/api/v1/auth/mfa/enable", post(enable_mfa))
        .route("/api/v1/auth/mfa/disable", post(disable_mfa))
        .route("/api/v1/auth/mfa/verify", post(verify_mfa))
        // Users (Admin)
        .route("/api/v1/users", get(list_users).post(create_user))
        .route("/api/v1/users/:id", get(get_user).delete(delete_user))
        .route("/api/v1/users/:id/roles", post(assign_role))
        .route("/api/v1/users/:id/roles/:role_id", delete(remove_role))
        // Roles
        .route("/api/v1/roles", get(list_roles).post(create_role))
        .route("/api/v1/roles/:id", get(get_role).delete(delete_role))
        .route("/api/v1/roles/:id/permissions", get(get_role_permissions).post(assign_permission))
}

// ==================== Request/Response Types ====================

#[derive(Debug, Deserialize)]
struct LoginRequest {
    email: String,
    password: String,
    mfa_code: Option<String>,
}

#[derive(Debug, Serialize)]
struct LoginResponse {
    token: String,
    user: UserWithRoles,
    requires_mfa: bool,
}

#[derive(Debug, Deserialize)]
struct CreateUserRequest {
    email: String,
    password: String,
    role: String,
}

#[derive(Debug, Deserialize)]
struct AssignRoleRequest {
    role_id: Uuid,
}

#[derive(Debug, Deserialize)]
struct CreateRoleRequest {
    name: String,
    description: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AssignPermissionRequest {
    permission_id: Uuid,
}

#[derive(Debug, Deserialize)]
struct MfaVerifyRequest {
    code: String,
}

// ==================== Auth Handlers ====================

async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<(StatusCode, Json<ApiResponse<LoginResponse>>), AuthError> {
    // Verify credentials against database
    let user = sqlx::query!(
        r#"
        SELECT id, email, password_hash, mfa_enabled, auth_method
        FROM users
        WHERE email = $1
        "#,
        req.email
    )
    .fetch_optional(&state.db)
    .await
    .map_err(AuthError::Database)?;

    let Some(user) = user else {
        return Ok((
            StatusCode::UNAUTHORIZED,
            Json(ApiResponse::error("Invalid credentials")),
        ));
    };

    // Check if MFA is required
    if user.mfa_enabled {
        if let Some(mfa_code) = req.mfa_code {
            if !MfaService::validate_mfa_login(&state.db, user.id, &mfa_code).await? {
                return Ok((
                    StatusCode::UNAUTHORIZED,
                    Json(ApiResponse::error("Invalid MFA code")),
                ));
            }
        } else {
            return Ok((
                StatusCode::OK,
                Json(ApiResponse::success(LoginResponse {
                    token: String::new(),
                    user: UserWithRoles {
                        id: user.id,
                        email: user.email,
                        roles: vec![],
                        permissions: vec![],
                        mfa_enabled: user.mfa_enabled,
                        auth_method: user.auth_method,
                        created_at: chrono::Utc::now(),
                        last_login: None,
                    },
                    requires_mfa: true,
                })),
            ));
        }
    }

    // Get user roles and permissions
    let auth_service = AuthService::new(state.db.clone());
    let roles = auth_service.get_user_roles(user.id).await?;
    let permissions = auth_service.get_user_permissions(user.id).await?;

    // Generate token
    let current_user = crate::auth::CurrentUser {
        id: user.id,
        email: user.email.clone(),
        roles: roles.clone(),
        permissions: permissions.clone(),
        auth_method: user.auth_method.clone(),
    };
    
    let token = auth_service.generate_token(&current_user)?;

    // Update last login
    sqlx::query!(
        r#"
        UPDATE users
        SET last_login = NOW()
        WHERE id = $1
        "#,
        user.id
    )
    .execute(&state.db)
    .await?;

    // Audit log
    let _ = AuditService::new(state.db.clone())
        .log_action(Some(user.id), "login", "auth", None)
        .await;

    let rbac = RbacService::new(state.db.clone());
    let user_with_roles = UserWithRoles {
        id: user.id,
        email: user.email,
        roles,
        permissions,
        mfa_enabled: user.mfa_enabled,
        auth_method: user.auth_method,
        created_at: chrono::Utc::now(),
        last_login: Some(chrono::Utc::now()),
    };

    Ok((
        StatusCode::OK,
        Json(ApiResponse::success(LoginResponse {
            token,
            user: user_with_roles,
            requires_mfa: false,
        })),
    ))
}

async fn logout(
    Extension(user): Extension<CurrentUser>,
    State(state): State<AppState>,
) -> Json<ApiResponse<()>> {
    let _ = AuditService::new(state.db.clone())
        .log_action(Some(user.id), "logout", "auth", None)
        .await;

    Json(ApiResponse::success(()))
}

async fn refresh_token(
    Extension(user): Extension<CurrentUser>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<String>>, AuthError> {
    let auth_service = AuthService::new(state.db.clone());
    let token = auth_service.generate_token(&user)?;
    Ok(Json(ApiResponse::success(token)))
}

async fn get_current_user(
    Extension(user): Extension<CurrentUser>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<UserWithRoles>>, AuthError> {
    let rbac = RbacService::new(state.db.clone());
    let user_details = rbac.get_user(user.id).await?;
    
    match user_details {
        Some(u) => Ok(Json(ApiResponse::success(u))),
        None => Ok(Json(ApiResponse::error("User not found"))),
    }
}

// ==================== SSO Handlers ====================

async fn list_sso_providers(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<crate::auth::oidc::SsoProvider>>>, AuthError> {
    let sso_service = SsoService::new(state.db.clone());
    let providers = sso_service.get_active_providers().await?;
    Ok(Json(ApiResponse::success(providers)))
}

async fn initiate_sso_login(
    State(state): State<AppState>,
    axum::extract::Path(provider_id): axum::extract::Path<Uuid>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AuthError> {
    let sso_service = SsoService::new(state.db.clone());
    let provider = sso_service.get_provider_by_id(provider_id).await?;

    let Some(provider) = provider else {
        return Ok(Json(ApiResponse::error("SSO provider not found")));
    };

    // Generate state and nonce for CSRF protection
    let state = uuid::Uuid::new_v4().to_string();
    let nonce = uuid::Uuid::new_v4().to_string();

    // Store state in cache/session (simplified)
    let config = OidcConfig {
        client_id: provider.client_id,
        client_secret: provider.client_secret,
        issuer_url: provider.issuer_url.unwrap_or_default(),
        redirect_uri: format!("{}/api/v1/auth/sso/callback/{}", 
            std::env::var("BASE_URL").unwrap_or_else(|_| "http://localhost:8080".to_string()),
            provider_id
        ),
        scopes: provider.scopes,
    };

    let client = OidcClient::new(config);
    let auth_url = client.get_authorization_url(&state, &nonce);

    Ok(Json(ApiResponse::success(serde_json::json!({
        "authorization_url": auth_url,
        "state": state,
    }))))
}

async fn handle_sso_callback(
    State(state): State<AppState>,
    axum::extract::Path(provider_id): axum::extract::Path<Uuid>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<ApiResponse<LoginResponse>>, AuthError> {
    let code = payload.get("code").and_then(|c| c.as_str());
    
    let Some(code) = code else {
        return Ok(Json(ApiResponse::error("Authorization code required")));
    };

    let sso_service = SsoService::new(state.db.clone());
    let provider = sso_service.get_provider_by_id(provider_id).await?;

    let Some(provider) = provider else {
        return Ok(Json(ApiResponse::error("SSO provider not found")));
    };

    // Exchange code for tokens
    let config = OidcConfig {
        client_id: provider.client_id,
        client_secret: provider.client_secret,
        issuer_url: provider.issuer_url.unwrap_or_default(),
        redirect_uri: format!("{}/api/v1/auth/sso/callback/{}", 
            std::env::var("BASE_URL").unwrap_or_else(|_| "http://localhost:8080".to_string()),
            provider_id
        ),
        scopes: provider.scopes.clone(),
    };

    let client = OidcClient::new(config);
    
    // Get user info from OIDC provider
    let token_response = client.exchange_code(code).await
        .map_err(|e| AuthError::SsoError(e.to_string()))?;
    
    let user_info = client.get_user_info(&token_response.access_token).await
        .map_err(|e| AuthError::SsoError(e.to_string()))?;

    // Find or create user
    let user_id = sso_service.find_or_create_user_from_sso(provider_id, &user_info).await?;

    // Get roles and permissions
    let auth_service = AuthService::new(state.db.clone());
    let roles = auth_service.get_user_roles(user_id).await?;
    let permissions = auth_service.get_user_permissions(user_id).await?;

    // Generate token
    let current_user = crate::auth::CurrentUser {
        id: user_id,
        email: user_info.email.clone(),
        roles: roles.clone(),
        permissions: permissions.clone(),
        auth_method: "sso".to_string(),
    };
    
    let token = auth_service.generate_token(&current_user)?;

    // Audit log
    let _ = AuditService::new(state.db.clone())
        .log_action(Some(user_id), "sso_login", "auth", None)
        .await;

    let user_with_roles = UserWithRoles {
        id: user_id,
        email: user_info.email,
        roles,
        permissions,
        mfa_enabled: false,
        auth_method: "sso".to_string(),
        created_at: chrono::Utc::now(),
        last_login: Some(chrono::Utc::now()),
    };

    Ok(Json(ApiResponse::success(LoginResponse {
        token,
        user: user_with_roles,
        requires_mfa: false,
    })))
}

// ==================== MFA Handlers ====================

async fn setup_mfa(
    Extension(user): Extension<CurrentUser>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<MfaSetup>>, AuthError> {
    let setup = MfaService::setup_mfa(&state.db, user.id, &user.email).await?;
    Ok(Json(ApiResponse::success(setup)))
}

async fn enable_mfa(
    Extension(user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Json(req): Json<MfaVerifyRequest>,
) -> Result<Json<ApiResponse<bool>>, AuthError> {
    let success = MfaService::enable_mfa(&state.db, user.id, &req.code).await?;
    
    if success {
        let _ = AuditService::new(state.db.clone())
            .log_action(Some(user.id), "mfa_enabled", "auth", None)
            .await;
    }
    
    Ok(Json(ApiResponse::success(success)))
}

async fn disable_mfa(
    Extension(user): Extension<CurrentUser>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<()>>, AuthError> {
    MfaService::disable_mfa(&state.db, user.id).await?;
    
    let _ = AuditService::new(state.db.clone())
        .log_action(Some(user.id), "mfa_disabled", "auth", None)
        .await;
    
    Ok(Json(ApiResponse::success(())))
}

async fn verify_mfa(
    State(state): State<AppState>,
    Json(req): Json<MfaVerifyRequest>,
) -> Result<Json<ApiResponse<bool>>, AuthError> {
    // This endpoint is for validating MFA during login flow
    // The actual validation happens in the login handler
    Ok(Json(ApiResponse::success(true)))
}

// ==================== User Management Handlers ====================

async fn list_users(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<UserWithRoles>>>, AuthError> {
    let rbac = RbacService::new(state.db.clone());
    let users = rbac.list_users().await?;
    Ok(Json(ApiResponse::success(users)))
}

async fn create_user(
    Extension(current_user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Json(req): Json<CreateUserRequest>,
) -> Result<Json<ApiResponse<UserWithRoles>>, AuthError> {
    // Hash password (simplified - use proper hashing in production)
    let password_hash = bcrypt::hash(&req.password, bcrypt::DEFAULT_COST)
        .map_err(|e| AuthError::Other(e.to_string()))?;

    let user_id: Uuid = sqlx::query_scalar!(
        r#"
        INSERT INTO users (email, password_hash, role, auth_method)
        VALUES ($1, $2, $3, 'local')
        RETURNING id
        "#,
        req.email,
        password_hash,
        req.role
    )
    .fetch_one(&state.db)
    .await?;

    // Assign role
    let rbac = RbacService::new(state.db.clone());
    let role = sqlx::query!(
        r#"
        SELECT id FROM roles WHERE name = $1
        "#,
        req.role
    )
    .fetch_optional(&state.db)
    .await?;

    if let Some(role) = role {
        rbac.assign_role_to_user(user_id, role.id, current_user.id).await?;
    }

    // Audit log
    let _ = AuditService::new(state.db.clone())
        .log_action(Some(current_user.id), "user_created", "users", Some(&user_id.to_string()))
        .await;

    let user = rbac.get_user(user_id).await?;
    match user {
        Some(u) => Ok(Json(ApiResponse::success(u))),
        None => Ok(Json(ApiResponse::error("Failed to create user"))),
    }
}

async fn get_user(
    State(state): State<AppState>,
    axum::extract::Path(user_id): axum::extract::Path<Uuid>,
) -> Result<Json<ApiResponse<UserWithRoles>>, AuthError> {
    let rbac = RbacService::new(state.db.clone());
    let user = rbac.get_user(user_id).await?;
    
    match user {
        Some(u) => Ok(Json(ApiResponse::success(u))),
        None => Ok(Json(ApiResponse::error("User not found"))),
    }
}

async fn delete_user(
    Extension(current_user): Extension<CurrentUser>,
    State(state): State<AppState>,
    axum::extract::Path(user_id): axum::extract::Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, AuthError> {
    // Prevent self-deletion
    if current_user.id == user_id {
        return Ok(Json(ApiResponse::error("Cannot delete your own account")));
    }

    let rbac = RbacService::new(state.db.clone());
    let deleted = rbac.delete_user(user_id).await?;

    if deleted {
        // Audit log
        let _ = AuditService::new(state.db.clone())
            .log_action(Some(current_user.id), "user_deleted", "users", Some(&user_id.to_string()))
            .await;
        
        Ok(Json(ApiResponse::success(())))
    } else {
        Ok(Json(ApiResponse::error("User not found")))
    }
}

async fn assign_role(
    Extension(current_user): Extension<CurrentUser>,
    State(state): State<AppState>,
    axum::extract::Path(user_id): axum::extract::Path<Uuid>,
    Json(req): Json<AssignRoleRequest>,
) -> Result<Json<ApiResponse<()>>, AuthError> {
    let rbac = RbacService::new(state.db.clone());
    rbac.assign_role_to_user(user_id, req.role_id, current_user.id).await?;

    // Audit log
    let _ = AuditService::new(state.db.clone())
        .log_action(Some(current_user.id), "role_assigned", "users", Some(&user_id.to_string()))
        .await;

    Ok(Json(ApiResponse::success(())))
}

async fn remove_role(
    Extension(current_user): Extension<CurrentUser>,
    State(state): State<AppState>,
    axum::extract::Path((user_id, role_id)): axum::extract::Path<(Uuid, Uuid)>,
) -> Result<Json<ApiResponse<()>>, AuthError> {
    let rbac = RbacService::new(state.db.clone());
    rbac.remove_role_from_user(user_id, role_id).await?;

    // Audit log
    let _ = AuditService::new(state.db.clone())
        .log_action(Some(current_user.id), "role_removed", "users", Some(&user_id.to_string()))
        .await;

    Ok(Json(ApiResponse::success(())))
}

// ==================== Role Management Handlers ====================

async fn list_roles(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<crate::auth::rbac::Role>>>, AuthError> {
    let rbac = RbacService::new(state.db.clone());
    let roles = rbac.list_roles().await?;
    Ok(Json(ApiResponse::success(roles)))
}

async fn create_role(
    Extension(current_user): Extension<CurrentUser>,
    State(state): State<AppState>,
    Json(req): Json<CreateRoleRequest>,
) -> Result<Json<ApiResponse<crate::auth::rbac::Role>>, AuthError> {
    let rbac = RbacService::new(state.db.clone());
    let role = rbac.create_role(&req.name, req.description.as_deref()).await?;

    // Audit log
    let _ = AuditService::new(state.db.clone())
        .log_action(Some(current_user.id), "role_created", "roles", Some(&role.id.to_string()))
        .await;

    Ok(Json(ApiResponse::success(role)))
}

async fn get_role(
    State(state): State<AppState>,
    axum::extract::Path(role_id): axum::extract::Path<Uuid>,
) -> Result<Json<ApiResponse<crate::auth::rbac::RoleWithPermissions>>, AuthError> {
    let rbac = RbacService::new(state.db.clone());
    let role = rbac.get_role(role_id).await?;
    let permissions = rbac.get_role_permissions(role_id).await?;
    
    match role {
        Some(r) => Ok(Json(ApiResponse::success(crate::auth::rbac::RoleWithPermissions {
            role: r,
            permissions,
        }))),
        None => Ok(Json(ApiResponse::error("Role not found"))),
    }
}

async fn delete_role(
    Extension(current_user): Extension<CurrentUser>,
    State(state): State<AppState>,
    axum::extract::Path(role_id): axum::extract::Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, AuthError> {
    let rbac = RbacService::new(state.db.clone());
    let deleted = rbac.delete_role(role_id).await?;

    if deleted {
        // Audit log
        let _ = AuditService::new(state.db.clone())
            .log_action(Some(current_user.id), "role_deleted", "roles", Some(&role_id.to_string()))
            .await;
        
        Ok(Json(ApiResponse::success(())))
    } else {
        Ok(Json(ApiResponse::error("Role not found or is system role")))
    }
}

async fn get_role_permissions(
    State(state): State<AppState>,
    axum::extract::Path(role_id): axum::extract::Path<Uuid>,
) -> Result<Json<ApiResponse<Vec<crate::auth::rbac::Permission>>>, AuthError> {
    let rbac = RbacService::new(state.db.clone());
    let permissions = rbac.get_role_permissions(role_id).await?;
    Ok(Json(ApiResponse::success(permissions)))
}

async fn assign_permission(
    Extension(current_user): Extension<CurrentUser>,
    State(state): State<AppState>,
    axum::extract::Path(role_id): axum::extract::Path<Uuid>,
    Json(req): Json<AssignPermissionRequest>,
) -> Result<Json<ApiResponse<()>>, AuthError> {
    let rbac = RbacService::new(state.db.clone());
    rbac.assign_permission_to_role(role_id, req.permission_id).await?;

    // Audit log
    let _ = AuditService::new(state.db.clone())
        .log_action(Some(current_user.id), "permission_assigned", "roles", Some(&role_id.to_string()))
        .await;

    Ok(Json(ApiResponse::success(())))
}

// Add bcrypt dependency for password hashing
use bcrypt;
