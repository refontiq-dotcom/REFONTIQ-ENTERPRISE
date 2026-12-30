//! Gestion des utilisateurs (User Service).
//!
//! Fournit les opérations CRUD pour les utilisateurs du système.
//! Toutes les requêtes passent par les couches repositories pour l'abstraction DB.
//!
//! Version dynamique qui fonctionne sans cargo sqlx prepare
//! (mais nécessite PostgreSQL en runtime).

use crate::errors::AppError;
use crate::modules::identity::dto::{
    CreateUserRequest, UpdateUserRequest, UserResponse, UserStatus,
};
use sqlx::postgres::PgRow;
use sqlx::{FromRow, PgPool, Row};
use uuid::Uuid;

/// Entité User dans la base de données.
#[derive(Debug, Clone)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String, // jamais exposé en JSON
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub team_id: Option<Uuid>,
    pub status: UserStatus,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl User {
    /// Retourne le nom complet de l'utilisateur ou None si non défini.
    pub fn full_name(&self) -> Option<String> {
        match (&self.first_name, &self.last_name) {
            (Some(p), Some(n)) => Some(format!("{} {}", p, n)),
            (Some(p), None) => Some(p.clone()),
            (None, Some(n)) => Some(n.clone()),
            (None, None) => None,
        }
    }

    /// Convertit en DTO de réponse.
    pub fn to_response(&self) -> UserResponse {
        UserResponse {
            id: self.id,
            email: self.email.clone(),
            full_name: self.full_name(),
            first_name: self.first_name.clone(),
            last_name: self.last_name.clone(),
            team_id: self.team_id,
            status: self.status,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

impl FromRow<'_, PgRow> for User {
    fn from_row(row: &PgRow) -> Result<Self, sqlx::Error> {
        let status_str: &str = row.get("status");
        let status = match status_str {
            "active" => UserStatus::Active,
            "inactive" => UserStatus::Inactive,
            "pending" => UserStatus::Pending,
            "suspended" => UserStatus::Suspended,
            _ => UserStatus::Active,
        };

        Ok(User {
            id: row.get("id"),
            email: row.get("email"),
            password_hash: row.get("password_hash"),
            first_name: row.get::<Option<String>, _>("first_name"),
            last_name: row.get::<Option<String>, _>("last_name"),
            team_id: row.get::<Option<Uuid>, _>("team_id"),
            status,
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        })
    }
}

/// Repository pour les opérations utilisateurs en base de données.
pub struct UserRepository {
    pool: PgPool,
}

impl UserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Recherche un utilisateur par son ID.
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, AppError> {
        sqlx::query_as::<_, User>("SELECT id, email, password_hash, first_name, last_name, team_id, status, created_at, updated_at FROM users WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(AppError::from)
    }

    /// Recherche un utilisateur par son email.
    pub async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        sqlx::query_as::<_, User>("SELECT id, email, password_hash, first_name, last_name, team_id, status, created_at, updated_at FROM users WHERE email = $1 AND deleted_at IS NULL")
            .bind(email)
            .fetch_optional(&self.pool)
            .await
            .map_err(AppError::from)
    }

    /// Création d'un nouvel utilisateur.
    pub async fn create(
        &self,
        req: &CreateUserRequest,
        password_hash: &str,
    ) -> Result<User, AppError> {
        sqlx::query_as::<_, User>("INSERT INTO users (email, password_hash, first_name, last_name, team_id, status, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6, NOW(), NOW()) RETURNING id, email, password_hash, first_name, last_name, team_id, status, created_at, updated_at")
            .bind(&req.email)
            .bind(password_hash)
            .bind(&req.first_name)
            .bind(&req.last_name)
            .bind(&req.team_id)
            .bind("active")
            .fetch_one(&self.pool)
            .await
            .map_err(AppError::from)
    }

    /// Mise à jour partielle d'un utilisateur.
    pub async fn update(&self, id: Uuid, req: &UpdateUserRequest) -> Result<User, AppError> {
        // On récupère l'utilisateur existant pour appliquer les champs modifiés
        let existing = self
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found(format!("User {}", id)))?;

        sqlx::query_as::<_, User>("UPDATE users SET first_name = $1, last_name = $2, team_id = $3, status = $4, updated_at = NOW() WHERE id = $5 AND deleted_at IS NULL RETURNING id, email, password_hash, first_name, last_name, team_id, status, created_at, updated_at")
            .bind(req.first_name.as_ref())
            .bind(req.last_name.as_ref())
            .bind(req.team_id)
            .bind(match req.status {
                Some(UserStatus::Active) => "active",
                Some(UserStatus::Inactive) => "inactive",
                Some(UserStatus::Pending) => "pending",
                Some(UserStatus::Suspended) => "suspended",
                None => match existing.status {
                    UserStatus::Active => "active",
                    UserStatus::Inactive => "inactive",
                    UserStatus::Pending => "pending",
                    UserStatus::Suspended => "suspended",
                },
            })
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .map_err(AppError::from)
    }

    /// Liste les utilisateurs (avec pagination).
    pub async fn list(&self, limit: i64, offset: i64) -> Result<Vec<User>, AppError> {
        sqlx::query_as::<_, User>("SELECT id, email, password_hash, first_name, last_name, team_id, status, created_at, updated_at FROM users WHERE deleted_at IS NULL ORDER BY created_at DESC LIMIT $1 OFFSET $2")
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.pool)
            .await
            .map_err(AppError::from)
    }

    /// Suppression logique d'un utilisateur.
    pub async fn delete(&self, id: Uuid) -> Result<bool, AppError> {
        sqlx::query("UPDATE users SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(AppError::from)
            .map(|r| r.rows_affected() > 0)
    }
}
