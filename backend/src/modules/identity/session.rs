//! Persistance des sessions de refresh tokens.
//!
//! Chaque refresh token émis (identifié par son `jti`) est enregistré dans la
//! table `refresh_token_sessions` (migration 0005). Cette persistance permet :
//!
//! - la **rotation** : à chaque `/auth/refresh`, l'ancienne session est révoquée
//!   et remplacée par une nouvelle (`replaced_by`) ;
//! - la **détention d'un jeton réutilisé** : si un refresh token déjà révoqué est
//!   présenté, toutes les sessions de l'utilisateur sont révoquées (vol de jeton) ;
//! - la **déconnexion effective** : `/auth/logout` révoque toutes les sessions de
//!   l'utilisateur côté serveur.

#![allow(dead_code)]

use crate::errors::AppError;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

/// Résultat de la rotation : indique si l'ancienne session a bien été trouvée active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RotateOutcome {
    /// Rotation réussie (ancienne session révoquée, nouvelle enregistrée).
    Ok,
    /// La session n'existe pas (token inconnu).
    Unknown,
    /// La session était déjà révoquée : réutilisation détectée,
    /// toutes les sessions de l'utilisateur ont été révoquées.
    Reused,
}

/// Repository des sessions de refresh tokens.
pub struct SessionRepository {
    pool: PgPool,
}

impl SessionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Enregistre une nouvelle session (nouveau refresh token émis).
    pub async fn record(
        &self,
        user_id: Uuid,
        jti: Uuid,
        expires_at: DateTime<Utc>,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO refresh_token_sessions (jti, user_id, expires_at) VALUES ($1, $2, $3)",
        )
        .bind(jti)
        .bind(user_id)
        .bind(expires_at)
        .execute(&self.pool)
        .await
        .map_err(AppError::from)?;
        Ok(())
    }

    /// Revoque une session précise (sans effet si elle est déjà révoquée).
    pub async fn revoke(&self, jti: Uuid) -> Result<(), AppError> {
        sqlx::query(
            "UPDATE refresh_token_sessions SET revoked_at = COALESCE(revoked_at, now()) WHERE jti = $1 AND revoked_at IS NULL",
        )
        .bind(jti)
        .execute(&self.pool)
        .await
        .map_err(AppError::from)?;
        Ok(())
    }

    /// Revoque toutes les sessions actives d'un utilisateur (déconnexion effective).
    pub async fn revoke_all(&self, user_id: Uuid) -> Result<(), AppError> {
        sqlx::query(
            "UPDATE refresh_token_sessions SET revoked_at = COALESCE(revoked_at, now()) WHERE user_id = $1 AND revoked_at IS NULL",
        )
        .bind(user_id)
        .execute(&self.pool)
        .await
        .map_err(AppError::from)?;
        Ok(())
    }

    /// Nettoie les sessions expirées depuis plus de 30 jours.
    pub async fn prune(&self) -> Result<u64, AppError> {
        let result = sqlx::query(
            "DELETE FROM refresh_token_sessions WHERE expires_at < now() - INTERVAL '30 days'",
        )
        .execute(&self.pool)
        .await
        .map_err(AppError::from)?;
        Ok(result.rows_affected())
    }

    /// Rotation d'une session : révoque `old_jti` et enregistre `new_jti`.
    ///
    /// Si `old_jti` était déjà révoquée, il s'agit d'une réutilisation d'un jeton
    /// dont la session a été remplacée (vol probable) : toutes les sessions de
    /// l'utilisateur sont alors révoquées et [`RotateOutcome::Reused`] est retourné.
    pub async fn rotate(
        &self,
        old_jti: Uuid,
        new_jti: Uuid,
        user_id: Uuid,
        expires_at: DateTime<Utc>,
    ) -> Result<RotateOutcome, AppError> {
        let mut tx = self.pool.begin().await.map_err(AppError::from)?;

        let state: Option<(bool, bool)> =
            sqlx::query_as(
                "SELECT revoked_at IS NOT NULL, expires_at > now() FROM refresh_token_sessions WHERE jti = $1 AND user_id = $2",
            )
            .bind(old_jti)
            .bind(user_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(AppError::from)?;

        match state {
            None => {
                tx.rollback().await.map_err(AppError::from)?;
                Ok(RotateOutcome::Unknown)
            }
            Some((true, _)) => {
                // Réutilisation détectée : révoque l'ensemble des sessions de l'utilisateur.
                sqlx::query(
                    "UPDATE refresh_token_sessions SET revoked_at = COALESCE(revoked_at, now()) WHERE user_id = $1 AND revoked_at IS NULL",
                )
                .bind(user_id)
                .execute(&mut *tx)
                .await
                .map_err(AppError::from)?;
                tx.commit().await.map_err(AppError::from)?;
                Ok(RotateOutcome::Reused)
            }
            Some((false, _)) => {
                // Session active ou expirée : on la clôt et on enregistre la nouvelle.
                sqlx::query(
                    "UPDATE refresh_token_sessions SET revoked_at = COALESCE(revoked_at, now()), replaced_by = $1 WHERE jti = $2",
                )
                .bind(new_jti)
                .bind(old_jti)
                .execute(&mut *tx)
                .await
                .map_err(AppError::from)?;
                sqlx::query(
                    "INSERT INTO refresh_token_sessions (jti, user_id, expires_at) VALUES ($1, $2, $3)",
                )
                .bind(new_jti)
                .bind(user_id)
                .bind(expires_at)
                .execute(&mut *tx)
                .await
                .map_err(AppError::from)?;
                tx.commit().await.map_err(AppError::from)?;
                Ok(RotateOutcome::Ok)
            }
        }
    }
}
