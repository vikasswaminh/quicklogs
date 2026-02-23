use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Role {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub is_system: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Permission {
    pub id: Uuid,
    pub resource: String,
    pub action: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct UserRole {
    pub id: Uuid,
    pub user_id: Uuid,
    pub role_id: Uuid,
    pub assigned_by: Option<Uuid>,
    pub assigned_at: chrono::DateTime<chrono::Utc>,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoleWithPermissions {
    #[serde(flatten)]
    pub role: Role,
    pub permissions: Vec<Permission>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserWithRoles {
    pub id: Uuid,
    pub email: String,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
    pub mfa_enabled: bool,
    pub auth_method: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_login: Option<chrono::DateTime<chrono::Utc>>,
}

pub struct RbacService {
    db: PgPool,
}

impl RbacService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    // Role Management
    pub async fn list_roles(&self) -> Result<Vec<Role>, sqlx::Error> {
        sqlx::query_as::<_, Role>(
            r#"
            SELECT id, name, description, is_system
            FROM roles
            ORDER BY is_system DESC, name ASC
            "#
        )
        .fetch_all(&self.db)
        .await
    }

    pub async fn get_role(&self, id: Uuid) -> Result<Option<Role>, sqlx::Error> {
        sqlx::query_as::<_, Role>(
            r#"
            SELECT id, name, description, is_system
            FROM roles
            WHERE id = $1
            "#
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await
    }

    pub async fn create_role(
        &self,
        name: &str,
        description: Option<&str>,
    ) -> Result<Role, sqlx::Error> {
        sqlx::query_as::<_, Role>(
            r#"
            INSERT INTO roles (name, description, is_system)
            VALUES ($1, $2, false)
            RETURNING id, name, description, is_system
            "#
        )
        .bind(name)
        .bind(description)
        .fetch_one(&self.db)
        .await
    }

    pub async fn delete_role(&self, id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query(
            r#"
            DELETE FROM roles
            WHERE id = $1 AND is_system = false
            "#
        )
        .bind(id)
        .execute(&self.db)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    // Permission Management
    pub async fn list_permissions(&self) -> Result<Vec<Permission>, sqlx::Error> {
        sqlx::query_as::<_, Permission>(
            r#"
            SELECT id, resource, action, description
            FROM permissions
            ORDER BY resource, action
            "#
        )
        .fetch_all(&self.db)
        .await
    }

    pub async fn get_role_permissions(&self, role_id: Uuid) -> Result<Vec<Permission>, sqlx::Error> {
        sqlx::query_as::<_, Permission>(
            r#"
            SELECT p.id, p.resource, p.action, p.description
            FROM permissions p
            JOIN role_permissions rp ON p.id = rp.permission_id
            WHERE rp.role_id = $1
            ORDER BY p.resource, p.action
            "#
        )
        .bind(role_id)
        .fetch_all(&self.db)
        .await
    }

    pub async fn assign_permission_to_role(
        &self,
        role_id: Uuid,
        permission_id: Uuid,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO role_permissions (role_id, permission_id)
            VALUES ($1, $2)
            ON CONFLICT DO NOTHING
            "#
        )
        .bind(role_id)
        .bind(permission_id)
        .execute(&self.db)
        .await?;

        Ok(())
    }

    pub async fn remove_permission_from_role(
        &self,
        role_id: Uuid,
        permission_id: Uuid,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            DELETE FROM role_permissions
            WHERE role_id = $1 AND permission_id = $2
            "#
        )
        .bind(role_id)
        .bind(permission_id)
        .execute(&self.db)
        .await?;

        Ok(())
    }

    // User Role Assignment
    pub async fn assign_role_to_user(
        &self,
        user_id: Uuid,
        role_id: Uuid,
        assigned_by: Uuid,
    ) -> Result<UserRole, sqlx::Error> {
        sqlx::query_as::<_, UserRole>(
            r#"
            INSERT INTO user_roles (user_id, role_id, assigned_by, assigned_at)
            VALUES ($1, $2, $3, NOW())
            ON CONFLICT (user_id, role_id) DO UPDATE
            SET assigned_by = $3, assigned_at = NOW()
            RETURNING id, user_id, role_id, assigned_by, assigned_at, expires_at
            "#
        )
        .bind(user_id)
        .bind(role_id)
        .bind(assigned_by)
        .fetch_one(&self.db)
        .await
    }

    pub async fn remove_role_from_user(
        &self,
        user_id: Uuid,
        role_id: Uuid,
    ) -> Result<bool, sqlx::Error> {
        let result = sqlx::query(
            r#"
            DELETE FROM user_roles
            WHERE user_id = $1 AND role_id = $2
            "#
        )
        .bind(user_id)
        .bind(role_id)
        .execute(&self.db)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn get_user_roles(&self, user_id: Uuid) -> Result<Vec<Role>, sqlx::Error> {
        sqlx::query_as::<_, Role>(
            r#"
            SELECT r.id, r.name, r.description, r.is_system
            FROM roles r
            JOIN user_roles ur ON r.id = ur.role_id
            WHERE ur.user_id = $1
            ORDER BY r.name
            "#
        )
        .bind(user_id)
        .fetch_all(&self.db)
        .await
    }

    // User Management
    pub async fn list_users(&self) -> Result<Vec<UserWithRoles>, sqlx::Error> {
        let rows = sqlx::query!(
            r#"
            SELECT 
                u.id,
                u.email,
                u.mfa_enabled,
                u.auth_method,
                u.created_at,
                u.last_login,
                COALESCE(
                    array_agg(DISTINCT r.name) FILTER (WHERE r.name IS NOT NULL),
                    ARRAY[]::varchar[]
                ) as "roles!: Vec<String>",
                COALESCE(
                    array_agg(DISTINCT p.resource || ':' || p.action) FILTER (WHERE p.resource IS NOT NULL),
                    ARRAY[]::varchar[]
                ) as "permissions!: Vec<String>"
            FROM users u
            LEFT JOIN user_roles ur ON u.id = ur.user_id
            LEFT JOIN roles r ON ur.role_id = r.id
            LEFT JOIN role_permissions rp ON r.id = rp.role_id
            LEFT JOIN permissions p ON rp.permission_id = p.id
            GROUP BY u.id, u.email, u.mfa_enabled, u.auth_method, u.created_at, u.last_login
            ORDER BY u.created_at DESC
            "#
        )
        .fetch_all(&self.db)
        .await?;

        Ok(rows.into_iter().map(|row| UserWithRoles {
            id: row.id,
            email: row.email,
            roles: row.roles,
            permissions: row.permissions,
            mfa_enabled: row.mfa_enabled,
            auth_method: row.auth_method,
            created_at: row.created_at,
            last_login: row.last_login,
        }).collect())
    }

    pub async fn get_user(&self, user_id: Uuid) -> Result<Option<UserWithRoles>, sqlx::Error> {
        let row = sqlx::query!(
            r#"
            SELECT 
                u.id,
                u.email,
                u.mfa_enabled,
                u.auth_method,
                u.created_at,
                u.last_login,
                COALESCE(
                    array_agg(DISTINCT r.name) FILTER (WHERE r.name IS NOT NULL),
                    ARRAY[]::varchar[]
                ) as "roles!: Vec<String>",
                COALESCE(
                    array_agg(DISTINCT p.resource || ':' || p.action) FILTER (WHERE p.resource IS NOT NULL),
                    ARRAY[]::varchar[]
                ) as "permissions!: Vec<String>"
            FROM users u
            LEFT JOIN user_roles ur ON u.id = ur.user_id
            LEFT JOIN roles r ON ur.role_id = r.id
            LEFT JOIN role_permissions rp ON r.id = rp.role_id
            LEFT JOIN permissions p ON rp.permission_id = p.id
            WHERE u.id = $1
            GROUP BY u.id, u.email, u.mfa_enabled, u.auth_method, u.created_at, u.last_login
            "#
        )
        .bind(user_id)
        .fetch_optional(&self.db)
        .await?;

        Ok(row.map(|row| UserWithRoles {
            id: row.id,
            email: row.email,
            roles: row.roles,
            permissions: row.permissions,
            mfa_enabled: row.mfa_enabled,
            auth_method: row.auth_method,
            created_at: row.created_at,
            last_login: row.last_login,
        }))
    }

    pub async fn delete_user(&self, user_id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query(
            r#"
            DELETE FROM users
            WHERE id = $1
            "#
        )
        .bind(user_id)
        .execute(&self.db)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn update_user_mfa(
        &self,
        user_id: Uuid,
        enabled: bool,
        secret: Option<&str>,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            UPDATE users
            SET mfa_enabled = $2, mfa_secret = $3
            WHERE id = $1
            "#
        )
        .bind(user_id)
        .bind(enabled)
        .bind(secret)
        .execute(&self.db)
        .await?;

        Ok(())
    }
}
