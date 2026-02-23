use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct SsoProvider {
    pub id: Uuid,
    pub name: String,
    pub provider_type: String,
    pub client_id: String,
    #[serde(skip_serializing)]
    pub client_secret: String,
    pub issuer_url: Option<String>,
    pub authorization_endpoint: Option<String>,
    pub token_endpoint: Option<String>,
    pub userinfo_endpoint: Option<String>,
    pub jwks_uri: Option<String>,
    pub scopes: Vec<String>,
    pub attribute_mappings: serde_json::Value,
    pub is_active: bool,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct UserSsoLink {
    pub id: Uuid,
    pub user_id: Uuid,
    pub provider_id: Uuid,
    pub external_user_id: String,
    pub external_email: String,
    pub raw_attributes: serde_json::Value,
    pub last_login_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OidcConfig {
    pub client_id: String,
    pub client_secret: String,
    pub issuer_url: String,
    pub redirect_uri: String,
    pub scopes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OidcTokenResponse {
    pub access_token: String,
    pub id_token: String,
    pub refresh_token: Option<String>,
    pub token_type: String,
    pub expires_in: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OidcUserInfo {
    pub sub: String,
    pub email: String,
    pub email_verified: Option<bool>,
    pub name: Option<String>,
    pub given_name: Option<String>,
    pub family_name: Option<String>,
    pub picture: Option<String>,
    pub groups: Option<Vec<String>>,
}

pub struct OidcClient {
    config: OidcConfig,
    http_client: reqwest::Client,
}

impl OidcClient {
    pub fn new(config: OidcConfig) -> Self {
        Self {
            config,
            http_client: reqwest::Client::new(),
        }
    }

    pub fn get_authorization_url(&self, state: &str, nonce: &str) -> String {
        let scopes = self.config.scopes.join(" ");
        format!(
            "{}/authorize?client_id={}&response_type=code&scope={}&redirect_uri={}&state={}&nonce={}",
            self.config.issuer_url,
            self.config.client_id,
            urlencoding::encode(&scopes),
            urlencoding::encode(&self.config.redirect_uri),
            state,
            nonce
        )
    }

    pub async fn exchange_code(&self, code: &str) -> anyhow::Result<OidcTokenResponse> {
        let mut params = HashMap::new();
        params.insert("grant_type", "authorization_code");
        params.insert("code", code);
        params.insert("redirect_uri", &self.config.redirect_uri);
        params.insert("client_id", &self.config.client_id);
        params.insert("client_secret", &self.config.client_secret);

        let response = self.http_client
            .post(format!("{}/token", self.config.issuer_url))
            .form(&params)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            anyhow::bail!("Token exchange failed: {}", error_text);
        }

        let token_response: OidcTokenResponse = response.json().await?;
        Ok(token_response)
    }

    pub async fn get_user_info(&self, access_token: &str) -> anyhow::Result<OidcUserInfo> {
        let response = self.http_client
            .get(format!("{}/userinfo", self.config.issuer_url))
            .bearer_auth(access_token)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            anyhow::bail!("User info fetch failed: {}", error_text);
        }

        let user_info: OidcUserInfo = response.json().await?;
        Ok(user_info)
    }

    pub fn verify_id_token(&self, id_token: &str) -> anyhow::Result<OidcUserInfo> {
        // In production, implement proper JWT verification with JWKS
        // This is a simplified version
        let parts: Vec<&str> = id_token.split('.').collect();
        if parts.len() != 3 {
            anyhow::bail!("Invalid ID token format");
        }

        let payload = base64::Engine::decode(
            &base64::engine::general_purpose::URL_SAFE_NO_PAD,
            parts[1]
        )?;
        
        let user_info: OidcUserInfo = serde_json::from_slice(&payload)?;
        Ok(user_info)
    }
}

pub struct SsoService {
    db: PgPool,
}

impl SsoService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn get_active_providers(&self) -> Result<Vec<SsoProvider>, sqlx::Error> {
        sqlx::query_as::<_, SsoProvider>(
            r#"
            SELECT id, name, provider_type, client_id, client_secret,
                   issuer_url, authorization_endpoint, token_endpoint,
                   userinfo_endpoint, jwks_uri, scopes, attribute_mappings,
                   is_active, is_default
            FROM sso_providers
            WHERE is_active = true
            ORDER BY is_default DESC, name ASC
            "#
        )
        .fetch_all(&self.db)
        .await
    }

    pub async fn get_provider_by_id(&self, id: Uuid) -> Result<Option<SsoProvider>, sqlx::Error> {
        sqlx::query_as::<_, SsoProvider>(
            r#"
            SELECT id, name, provider_type, client_id, client_secret,
                   issuer_url, authorization_endpoint, token_endpoint,
                   userinfo_endpoint, jwks_uri, scopes, attribute_mappings,
                   is_active, is_default
            FROM sso_providers
            WHERE id = $1
            "#
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await
    }

    pub async fn create_provider(
        &self,
        name: &str,
        provider_type: &str,
        client_id: &str,
        client_secret: &str,
        issuer_url: Option<&str>,
        scopes: Vec<String>,
        created_by: Uuid,
    ) -> Result<SsoProvider, sqlx::Error> {
        sqlx::query_as::<_, SsoProvider>(
            r#"
            INSERT INTO sso_providers (
                name, provider_type, client_id, client_secret,
                issuer_url, scopes, is_active, is_default
            ) VALUES ($1, $2, $3, $4, $5, $6, true, false)
            RETURNING id, name, provider_type, client_id, client_secret,
                      issuer_url, authorization_endpoint, token_endpoint,
                      userinfo_endpoint, jwks_uri, scopes, attribute_mappings,
                      is_active, is_default
            "#
        )
        .bind(name)
        .bind(provider_type)
        .bind(client_id)
        .bind(client_secret)
        .bind(issuer_url)
        .bind(&scopes)
        .fetch_one(&self.db)
        .await
    }

    pub async fn find_or_create_user_from_sso(
        &self,
        provider_id: Uuid,
        user_info: &OidcUserInfo,
    ) -> Result<Uuid, sqlx::Error> {
        let mut tx = self.db.begin().await?;

        // Check if SSO link exists
        let existing_link: Option<UserSsoLink> = sqlx::query_as(
            r#"
            SELECT id, user_id, provider_id, external_user_id, external_email,
                   raw_attributes, last_login_at
            FROM user_sso_links
            WHERE provider_id = $1 AND external_user_id = $2
            "#
        )
        .bind(provider_id)
        .bind(&user_info.sub)
        .fetch_optional(&mut *tx)
        .await?;

        let user_id = if let Some(link) = existing_link {
            // Update last login
            sqlx::query(
                r#"
                UPDATE user_sso_links
                SET last_login_at = NOW(), raw_attributes = $1
                WHERE id = $2
                "#
            )
            .bind(serde_json::to_value(user_info).unwrap_or_default())
            .bind(link.id)
            .execute(&mut *tx)
            .await?;

            link.user_id
        } else {
            // Create new user
            let user_id: Uuid = sqlx::query_scalar(
                r#"
                INSERT INTO users (email, password_hash, role, auth_method, sso_provider_id)
                VALUES ($1, '', 'analyst', 'sso', $2)
                ON CONFLICT (email) DO UPDATE SET auth_method = 'sso', sso_provider_id = $2
                RETURNING id
                "#
            )
            .bind(&user_info.email)
            .bind(provider_id)
            .fetch_one(&mut *tx)
            .await?;

            // Create SSO link
            sqlx::query(
                r#"
                INSERT INTO user_sso_links (
                    user_id, provider_id, external_user_id, external_email,
                    raw_attributes, last_login_at
                ) VALUES ($1, $2, $3, $4, $5, NOW())
                "#
            )
            .bind(user_id)
            .bind(provider_id)
            .bind(&user_info.sub)
            .bind(&user_info.email)
            .bind(serde_json::to_value(user_info).unwrap_or_default())
            .execute(&mut *tx)
            .await?;

            // Assign default role
            sqlx::query(
                r#"
                INSERT INTO user_roles (user_id, role_id, assigned_at)
                SELECT $1, id, NOW() FROM roles WHERE name = 'analyst'
                ON CONFLICT DO NOTHING
                "#
            )
            .bind(user_id)
            .execute(&mut *tx)
            .await?;

            user_id
        };

        tx.commit().await?;
        Ok(user_id)
    }
}

// Helper module for base64 decoding
mod base64 {
    pub use base64::*;
}

use base64::Engine;
