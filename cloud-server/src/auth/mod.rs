use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
    http::StatusCode,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::sync::Arc;
use tracing::{debug, error, warn};

pub mod oidc;
pub mod rbac;
pub mod mfa;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
    pub auth_method: String,
    pub iat: i64,
    pub exp: i64,
}

#[derive(Debug, Clone)]
pub struct CurrentUser {
    pub id: uuid::Uuid,
    pub email: String,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
    pub auth_method: String,
}

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("Invalid token")]
    InvalidToken,
    #[error("Token expired")]
    TokenExpired,
    #[error("Insufficient permissions")]
    InsufficientPermissions,
    #[error("SSO provider error: {0}")]
    SsoError(String),
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Other error: {0}")]
    Other(String),
}

impl axum::response::IntoResponse for AuthError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            AuthError::InvalidToken => (StatusCode::UNAUTHORIZED, "Invalid token"),
            AuthError::TokenExpired => (StatusCode::UNAUTHORIZED, "Token expired"),
            AuthError::InsufficientPermissions => (StatusCode::FORBIDDEN, "Insufficient permissions"),
            AuthError::SsoError(_) => (StatusCode::BAD_GATEWAY, "SSO error"),
            AuthError::Database(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Database error"),
            AuthError::Other(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Internal error"),
        };
        
        let body = serde_json::json!({
            "success": false,
            "error": message,
        });
        
        (status, axum::Json(body)).into_response()
    }
}

pub struct AuthConfig {
    pub jwt_secret: String,
    pub jwt_expiration_hours: i64,
    pub enable_sso: bool,
}

impl AuthConfig {
    pub fn from_env() -> Self {
        Self {
            jwt_secret: std::env::var("JWT_SECRET")
                .unwrap_or_else(|_| "your-secret-key-change-in-production".to_string()),
            jwt_expiration_hours: std::env::var("JWT_EXPIRATION_HOURS")
                .unwrap_or_else(|_| "24".to_string())
                .parse()
                .unwrap_or(24),
            enable_sso: std::env::var("ENABLE_SSO")
                .unwrap_or_else(|_| "false".to_string())
                .parse()
                .unwrap_or(false),
        }
    }
}

#[derive(Clone)]
pub struct AuthService {
    db: PgPool,
    config: AuthConfig,
}

impl AuthService {
    pub fn new(db: PgPool) -> Self {
        Self {
            db,
            config: AuthConfig::from_env(),
        }
    }

    pub fn generate_token(&self, user: &CurrentUser) -> Result<String, AuthError> {
        let now = chrono::Utc::now().timestamp();
        let exp = now + (self.config.jwt_expiration_hours * 3600);

        let claims = Claims {
            sub: user.id.to_string(),
            email: user.email.clone(),
            roles: user.roles.clone(),
            permissions: user.permissions.clone(),
            auth_method: user.auth_method.clone(),
            iat: now,
            exp,
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.config.jwt_secret.as_bytes()),
        )
        .map_err(|e| AuthError::Other(e.to_string()))
    }

    pub fn verify_token(&self, token: &str) -> Result<Claims, AuthError> {
        let validation = Validation::default();
        
        decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.config.jwt_secret.as_bytes()),
            &validation,
        )
        .map(|data| data.claims)
        .map_err(|e| {
            if e.to_string().contains("Expired") {
                AuthError::TokenExpired
            } else {
                AuthError::InvalidToken
            }
        })
    }

    pub async fn get_user_permissions(&self, user_id: uuid::Uuid) -> Result<Vec<String>, sqlx::Error> {
        let permissions: Vec<String> = sqlx::query_scalar(
            r#"
            SELECT DISTINCT p.resource || ':' || p.action as permission
            FROM users u
            JOIN user_roles ur ON u.id = ur.user_id
            JOIN role_permissions rp ON ur.role_id = rp.role_id
            JOIN permissions p ON rp.permission_id = p.id
            WHERE u.id = $1
            "#
        )
        .bind(user_id)
        .fetch_all(&self.db)
        .await?;

        Ok(permissions)
    }

    pub async fn get_user_roles(&self, user_id: uuid::Uuid) -> Result<Vec<String>, sqlx::Error> {
        let roles: Vec<String> = sqlx::query_scalar(
            r#"
            SELECT r.name
            FROM user_roles ur
            JOIN roles r ON ur.role_id = r.id
            WHERE ur.user_id = $1
            "#
        )
        .bind(user_id)
        .fetch_all(&self.db)
        .await?;

        Ok(roles)
    }

    pub fn has_permission(&self, user: &CurrentUser, resource: &str, action: &str) -> bool {
        let required = format!("{}:{}", resource, action);
        user.permissions.contains(&required) || user.permissions.contains(&"*:*".to_string())
    }

    pub fn has_role(&self, user: &CurrentUser, role: &str) -> bool {
        user.roles.contains(&role.to_string())
    }
}

pub async fn auth_middleware(
    State(auth): State<AuthService>,
    mut request: Request,
    next: Next,
) -> Result<Response, AuthError> {
    let auth_header = request
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "));

    let token = match auth_header {
        Some(t) => t,
        None => {
            warn!("Missing authorization header");
            return Err(AuthError::InvalidToken);
        }
    };

    let claims = auth.verify_token(token)?;
    let user_id = uuid::Uuid::parse_str(&claims.sub)
        .map_err(|_| AuthError::InvalidToken)?;

    let current_user = CurrentUser {
        id: user_id,
        email: claims.email,
        roles: claims.roles,
        permissions: claims.permissions,
        auth_method: claims.auth_method,
    };

    request.extensions_mut().insert(current_user);
    Ok(next.run(request).await)
}

pub async fn optional_auth_middleware(
    State(auth): State<AuthService>,
    mut request: Request,
    next: Next,
) -> Response {
    let auth_header = request
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "));

    if let Some(token) = auth_header {
        if let Ok(claims) = auth.verify_token(token) {
            if let Ok(user_id) = uuid::Uuid::parse_str(&claims.sub) {
                let current_user = CurrentUser {
                    id: user_id,
                    email: claims.email,
                    roles: claims.roles,
                    permissions: claims.permissions,
                    auth_method: claims.auth_method,
                };
                request.extensions_mut().insert(current_user);
            }
        }
    }

    next.run(request).await
}

// Extension trait for extracting current user
pub trait AuthExtractor {
    fn current_user(&self) -> Option<&CurrentUser>;
}

impl AuthExtractor for axum::extract::Request {
    fn current_user(&self) -> Option<&CurrentUser> {
        self.extensions().get::<CurrentUser>()
    }
}
