//! Middleware d'authentification et d'autorisation.

use crate::errors::AppError;
use crate::modules::access_control::UserRoleRepository;
use crate::modules::identity::auth::AuthService;
use axum::{
    body::Body,
    extract::{Request, State},
    http::{header, HeaderMap, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::sync::Arc;
use uuid::Uuid;

/// Claims JWT extraites du token.
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub email: String,
}

/// État partagé pour le middleware (cloneable).
#[derive(Clone)]
pub struct AuthState {
    pub pool: sqlx::PgPool,
    pub auth_config: Arc<crate::modules::identity::auth::AuthConfig>,
}

impl AuthState {
    pub fn new(pool: sqlx::PgPool) -> Self {
        Self {
            pool,
            auth_config: Arc::new(crate::modules::identity::auth::AuthConfig::default()),
        }
    }
}

/// Extrait le user_id depuis le header Authorization.
async fn extract_user_from_token(
    headers: &HeaderMap,
    auth_config: &crate::modules::identity::auth::AuthConfig,
) -> Result<Option<AuthUser>, AppError> {
    let auth_header = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));

    let Some(token) = auth_header else {
        return Ok(None);
    };

    let claims = crate::modules::identity::auth::validate_access_token(token, auth_config)?;

    Ok(Some(AuthUser {
        user_id: claims.sub,
        email: claims.email,
    }))
}

/// Middleware d'authentification optionnelle (attache l'utilisateur s'il y a un token valide).
pub async fn optional_auth_middleware(
    State(state): State<AuthState>,
    mut request: Request,
    next: Next,
) -> Response {
    if let Ok(Some(auth_user)) =
        extract_user_from_token(request.headers(), &state.auth_config).await
    {
        request.extensions_mut().insert(auth_user);
    }
    next.run(request).await
}

/// Middleware d'authentification requise (rejette si pas de token valide).
pub async fn required_auth_middleware(
    State(state): State<AuthState>,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let auth_user = extract_user_from_token(request.headers(), &state.auth_config)
        .await?
        .ok_or_else(|| AppError::unauthorized("Token d'authentification requis"))?;

    request.extensions_mut().insert(auth_user);
    Ok(next.run(request).await)
}

/// Middleware d'autorisation par permission.
pub async fn require_permission_middleware(
    State(state): State<AuthState>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    // Récupérer la permission requise depuis les extensions (définie par le router)
    let permission_code = request
        .extensions()
        .get::<String>()
        .cloned()
        .ok_or_else(|| AppError::internal("Permission code not set in middleware"))?;

    // Récupérer l'utilisateur authentifié
    let auth_user = request
        .extensions()
        .get::<AuthUser>()
        .ok_or_else(|| AppError::unauthorized("Authentification requise"))?
        .clone();

    // Vérifier la permission
    let repo = UserRoleRepository::new(state.pool);
    let has_perm = repo
        .user_has_permission(auth_user.user_id, &permission_code)
        .await?;

    if !has_perm {
        return Err(AppError::unauthorized(format!(
            "Permission requise : {}",
            permission_code
        )));
    }

    Ok(next.run(request).await)
}

/// Extracteur pour récupérer l'utilisateur authentifié dans les handlers.
pub async fn get_auth_user(request: &Request) -> Option<AuthUser> {
    request.extensions().get::<AuthUser>().cloned()
}
