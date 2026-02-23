use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;
use base32::{Alphabet, encode as base32_encode, decode as base32_decode};
use hmac::{Hmac, Mac};
use sha1::Sha1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MfaSetup {
    pub secret: String,
    pub qr_code_uri: String,
    pub backup_codes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MfaVerifyRequest {
    pub user_id: Uuid,
    pub code: String,
}

pub struct MfaService;

impl MfaService {
    /// Generate a new TOTP secret
    pub fn generate_secret() -> String {
        let random_bytes: Vec<u8> = (0..20).map(|_| rand::random::<u8>()).collect();
        base32_encode(Alphabet::Rfc4648 { padding: false }, &random_bytes)
    }

    /// Generate backup codes
    pub fn generate_backup_codes(count: usize) -> Vec<String> {
        (0..count)
            .map(|_| {
                let bytes: Vec<u8> = (0..4).map(|_| rand::random::<u8>()).collect();
                hex::encode(bytes).to_uppercase()
            })
            .collect()
    }

    /// Generate QR code URI for authenticator apps
    pub fn generate_qr_uri(secret: &str, email: &str, issuer: &str) -> String {
        format!(
            "otpauth://totp/{}:{}?secret={}&issuer={}&algorithm=SHA1&digits=6&period=30",
            urlencoding::encode(issuer),
            urlencoding::encode(email),
            secret,
            urlencoding::encode(issuer)
        )
    }

    /// Verify TOTP code
    pub fn verify_code(secret: &str, code: &str) -> bool {
        if code.len() != 6 {
            return false;
        }

        let Ok(code_num) = code.parse::<u32>() else {
            return false;
        };

        let Some(secret_bytes) = base32_decode(Alphabet::Rfc4648 { padding: false }, secret) else {
            return false;
        };

        // Check current time window and adjacent windows (30 sec tolerance)
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        for offset in -1..=1i64 {
            let timestamp = now as i64 + (offset * 30);
            let expected_code = Self::generate_totp(&secret_bytes, timestamp as u64);
            
            if expected_code == code_num {
                return true;
            }
        }

        false
    }

    /// Generate TOTP code for a given timestamp
    fn generate_totp(secret: &[u8], timestamp: u64) -> u32 {
        let counter = timestamp / 30;
        
        type HmacSha1 = Hmac<Sha1>;
        let mut mac = HmacSha1::new_from_slice(secret).expect("HMAC can take key of any size");
        mac.update(&counter.to_be_bytes());
        let result = mac.finalize();
        let hash = result.into_bytes();

        // Dynamic truncation
        let offset = (hash[hash.len() - 1] & 0x0f) as usize;
        let binary = ((hash[offset] as u32 & 0x7f) << 24)
            | ((hash[offset + 1] as u32) << 16)
            | ((hash[offset + 2] as u32) << 8)
            | (hash[offset + 3] as u32);

        binary % 1_000_000
    }

    /// Verify backup code
    pub async fn verify_backup_code(
        db: &PgPool,
        user_id: Uuid,
        code: &str,
    ) -> Result<bool, sqlx::Error> {
        let row = sqlx::query!(
            r#"
            SELECT mfa_backup_codes
            FROM users
            WHERE id = $1
            "#,
            user_id
        )
        .fetch_optional(db)
        .await?;

        let Some(row) = row else {
            return Ok(false);
        };

        let backup_codes: Vec<String> = row.mfa_backup_codes.unwrap_or_default();
        let code_upper = code.to_uppercase();

        if backup_codes.contains(&code_upper) {
            // Remove used backup code
            let new_codes: Vec<String> = backup_codes
                .into_iter()
                .filter(|c| c != &code_upper)
                .collect();

            sqlx::query!(
                r#"
                UPDATE users
                SET mfa_backup_codes = $2
                WHERE id = $1
                "#,
                user_id,
                &new_codes
            )
            .execute(db)
            .await?;

            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Setup MFA for a user
    pub async fn setup_mfa(
        db: &PgPool,
        user_id: Uuid,
        email: &str,
    ) -> Result<MfaSetup, sqlx::Error> {
        let secret = Self::generate_secret();
        let backup_codes = Self::generate_backup_codes(10);
        let qr_uri = Self::generate_qr_uri(&secret, email, "EdgeAI Telemetry");

        // Hash backup codes before storing
        let hashed_codes: Vec<String> = backup_codes
            .iter()
            .map(|code| {
                use sha2::{Sha256, Digest};
                let mut hasher = Sha256::new();
                hasher.update(code.as_bytes());
                hex::encode(hasher.finalize())
            })
            .collect();

        sqlx::query!(
            r#"
            UPDATE users
            SET mfa_secret = $2, mfa_backup_codes = $3, mfa_enabled = false
            WHERE id = $1
            "#,
            user_id,
            secret,
            &hashed_codes
        )
        .execute(db)
        .await?;

        Ok(MfaSetup {
            secret,
            qr_code_uri: qr_uri,
            backup_codes,
        })
    }

    /// Enable MFA after verification
    pub async fn enable_mfa(
        db: &PgPool,
        user_id: Uuid,
        verification_code: &str,
    ) -> Result<bool, sqlx::Error> {
        let row = sqlx::query!(
            r#"
            SELECT mfa_secret
            FROM users
            WHERE id = $1
            "#,
            user_id
        )
        .fetch_optional(db)
        .await?;

        let Some(row) = row else {
            return Ok(false);
        };

        let Some(secret) = row.mfa_secret else {
            return Ok(false);
        };

        if Self::verify_code(&secret, verification_code) {
            sqlx::query!(
                r#"
                UPDATE users
                SET mfa_enabled = true
                WHERE id = $1
                "#,
                user_id
            )
            .execute(db)
            .await?;

            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Disable MFA
    pub async fn disable_mfa(
        db: &PgPool,
        user_id: Uuid,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            UPDATE users
            SET mfa_enabled = false, mfa_secret = NULL, mfa_backup_codes = '{}'
            WHERE id = $1
            "#,
            user_id
        )
        .execute(db)
        .await?;

        Ok(())
    }

    /// Validate MFA code during login
    pub async fn validate_mfa_login(
        db: &PgPool,
        user_id: Uuid,
        code: &str,
    ) -> Result<bool, sqlx::Error> {
        let row = sqlx::query!(
            r#"
            SELECT mfa_secret, mfa_enabled
            FROM users
            WHERE id = $1
            "#,
            user_id
        )
        .fetch_optional(db)
        .await?;

        let Some(row) = row else {
            return Ok(false);
        };

        if !row.mfa_enabled {
            return Ok(true);
        }

        let Some(secret) = row.mfa_secret else {
            return Ok(false);
        };

        // Try TOTP code first
        if Self::verify_code(&secret, code) {
            return Ok(true);
        }

        // Try backup code
        Self::verify_backup_code(db, user_id, code).await
    }
}
