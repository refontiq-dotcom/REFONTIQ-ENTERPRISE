//! Association utilisateur <-> rôles.

//! Association utilisateur <-> rôles.

use crate::errors::AppError;
use crate::modules::access_control::permission::Permission;
use crate::modules::access_control::role::Role;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, FromRow)]
pub struct UserRole {
    pub user_id: Uuid,
    pub role_id: Uuid,
    pub is_active: bool,
    pub assigned_at: chrono::DateTime<chrono::Utc>,
}

/// Repository pour les opérations sur les associations utilisateur-rôle.
pub struct UserRoleRepository {
    pool: PgPool,
}

impl UserRoleRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Récupère les rôles d'un utilisateur.
    pub async fn get_user_roles(&self, user_id: Uuid) -> Result<Vec<Role>, AppError> {
        sqlx::query_as::<_, Role>(
            r#"
            SELECT r.id, r.name, r.description, r.created_at
            FROM roles r
            JOIN user_roles ur ON r.id = ur.role_id
            WHERE ur.user_id = $1 AND ur.is_active = true
            ORDER BY r.name
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Récupère les permissions effectives d'un utilisateur (via ses rôles).
    pub async fn get_user_permissions(&self, user_id: Uuid) -> Result<Vec<Permission>, AppError> {
        sqlx::query_as::<_, Permission>(
            r#"
            SELECT DISTINCT p.id, p.code, p.description, p.module, p.action, p.created_at
            FROM permissions p
            JOIN role_permissions rp ON p.id = rp.permission_id
            JOIN user_roles ur ON rp.role_id = ur.role_id
            WHERE ur.user_id = $1 AND ur.is_active = true
            ORDER BY p.module, p.action
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Vérifie si un utilisateur a une permission spécifique.
    pub async fn user_has_permission(
        &self,
        user_id: Uuid,
        permission_code: &str,
    ) -> Result<bool, AppError> {
        let count: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*)
            FROM permissions p
            JOIN role_permissions rp ON p.id = rp.permission_id
            JOIN user_roles ur ON rp.role_id = ur.role_id
            WHERE ur.user_id = $1 AND ur.is_active = true AND p.code = $2
            "#,
        )
        .bind(user_id)
        .bind(permission_code)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)?;

        Ok(count > 0)
    }

    /// Assigne un rôle à un utilisateur.
    pub async fn assign_role(&self, user_id: Uuid, role_id: Uuid) -> Result<bool, AppError> {
        let result = sqlx::query(
            "INSERT INTO user_roles (user_id, role_id, is_active) VALUES ($1, $2, true) ON CONFLICT (user_id, role_id) DO UPDATE SET is_active = true"
        )
        .bind(user_id)
        .bind(role_id)
        .execute(&self.pool)
        .await
        .map_err(AppError::from)?;
        Ok(result.rows_affected() > 0)
    }

    /// Retire un rôle d'un utilisateur.
    pub async fn remove_role(&self, user_id: Uuid, role_id: Uuid) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE user_roles SET is_active = false WHERE user_id = $1 AND role_id = $2",
        )
        .bind(user_id)
        .bind(role_id)
        .execute(&self.pool)
        .await
        .map_err(AppError::from)?;
        Ok(result.rows_affected() > 0)
    }

    /// Remplace tous les rôles d'un utilisateur.
    pub async fn set_roles(&self, user_id: Uuid, role_ids: &[Uuid]) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await.map_err(AppError::from)?;

        // Désactiver tous les rôles existants
        sqlx::query("UPDATE user_roles SET is_active = false WHERE user_id = $1")
            .bind(user_id)
            .execute(&mut *tx)
            .await
            .map_err(AppError::from)?;

        // Assigner les nouveaux rôles
        for role_id in role_ids {
            sqlx::query(
                "INSERT INTO user_roles (user_id, role_id, is_active) VALUES ($1, $2, true) ON CONFLICT (user_id, role_id) DO UPDATE SET is_active = true"
            )
            .bind(user_id)
            .bind(*role_id)
            .execute(&mut *tx)
            .await
            .map_err(AppError::from)?;
        }

        tx.commit().await.map_err(AppError::from)?;
        Ok(())
    }
}
