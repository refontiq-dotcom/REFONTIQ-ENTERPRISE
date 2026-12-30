//! Gestion des permissions individuelles.

use crate::errors::AppError;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, FromRow)]
pub struct Permission {
    pub id: Uuid,
    pub code: String,
    pub description: String,
    pub module: String,
    pub action: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl Permission {
    pub fn parse(code: &str) -> Option<(String, String)> {
        let parts: Vec<&str> = code.splitn(2, ':').collect();
        if parts.len() == 2 {
            Some((parts[0].to_string(), parts[1].to_string()))
        } else {
            None
        }
    }
}

/// Repository pour les opérations sur les permissions.
pub struct PermissionRepository {
    pool: PgPool,
}

impl PermissionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Trouve une permission par son ID.
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Permission>, AppError> {
        sqlx::query_as::<_, Permission>(
            "SELECT id, code, description, module, action, created_at FROM permissions WHERE id = $1"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Trouve une permission par son code.
    pub async fn find_by_code(&self, code: &str) -> Result<Option<Permission>, AppError> {
        sqlx::query_as::<_, Permission>(
            "SELECT id, code, description, module, action, created_at FROM permissions WHERE code = $1"
        )
        .bind(code)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Liste toutes les permissions (avec pagination).
    pub async fn list(&self, limit: i64, offset: i64) -> Result<Vec<Permission>, AppError> {
        sqlx::query_as::<_, Permission>(
            "SELECT id, code, description, module, action, created_at FROM permissions ORDER BY module, action LIMIT $1 OFFSET $2"
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Liste les permissions par module.
    pub async fn list_by_module(&self, module: &str) -> Result<Vec<Permission>, AppError> {
        sqlx::query_as::<_, Permission>(
            "SELECT id, code, description, module, action, created_at FROM permissions WHERE module = $1 ORDER BY action"
        )
        .bind(module)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Crée une nouvelle permission.
    pub async fn create(
        &self,
        code: &str,
        description: &str,
        module: &str,
        action: &str,
    ) -> Result<Permission, AppError> {
        sqlx::query_as::<_, Permission>(
            "INSERT INTO permissions (code, description, module, action) VALUES ($1, $2, $3, $4) RETURNING id, code, description, module, action, created_at"
        )
        .bind(code)
        .bind(description)
        .bind(module)
        .bind(action)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Met à jour une permission.
    pub async fn update(&self, id: Uuid, description: &str) -> Result<Permission, AppError> {
        sqlx::query_as::<_, Permission>(
            "UPDATE permissions SET description = $1 WHERE id = $2 RETURNING id, code, description, module, action, created_at"
        )
        .bind(description)
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Supprime une permission.
    pub async fn delete(&self, id: Uuid) -> Result<bool, AppError> {
        let result = sqlx::query("DELETE FROM permissions WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(AppError::from)?;
        Ok(result.rows_affected() > 0)
    }
}
