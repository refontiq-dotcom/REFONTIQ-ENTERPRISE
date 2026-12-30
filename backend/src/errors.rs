//! Type d'erreur global de l'application.
//!
//! Converti en réponse JSON d'API par IntoResponse (axum).

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;
use thiserror::Error;

/// Erreurs applicatives renvoyées par l'API.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("non autorisé : {0}")]
    Unauthorized(String),

    #[error("introuvable : {0}")]
    NotFound(String),

    #[error("erreur interne : {0}")]
    Internal(String),

    #[error("erreur base de données : {0}")]
    Db(#[from] sqlx::Error),

    #[error("erreur JSON : {0}")]
    Json(#[from] serde_json::Error),
}

impl AppError {
    pub fn unauthorized(msg: impl Into<String>) -> Self {
        Self::Unauthorized(msg.into())
    }
    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::NotFound(msg.into())
    }
    pub fn internal(msg: impl Into<String>) -> Self {
        Self::Internal(msg.into())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match &self {
            AppError::Unauthorized(m) => (StatusCode::UNAUTHORIZED, "unauthorized", m.clone()),
            AppError::NotFound(m) => (StatusCode::NOT_FOUND, "not_found", m.clone()),
            AppError::Db(_) => (
                StatusCode::BAD_GATEWAY,
                "database_error",
                "erreur de base de données".to_string(),
            ),
            AppError::Json(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "serialization_error",
                "erreur de sérialisation".to_string(),
            ),
            AppError::Internal(m) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
                m.clone(),
            ),
        };
        (
            status,
            Json(json!({ "error": { "code": code, "message": message } })),
        )
            .into_response()
    }
}
