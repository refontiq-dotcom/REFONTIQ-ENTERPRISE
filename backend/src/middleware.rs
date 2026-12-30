//! Middleware d'authentification et aide à l'autorisation RBAC.

use crate::errors::AppError;
use crate::modules::access_control::UserRoleRepository;
use axum::{
    extract::{FromRequestParts, Request, State},
    http::{header, HeaderMap},
    middleware::Next,
    response::Response,
};
use std::sync::Arc;
use uuid::Uuid;

/// Identité de l'utilisateur authentifié (extraite du JWT access token).
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
}

/// État partagé pour le middleware (cloneable).
#[derive(Clone)]
pub struct AuthState {
    pub auth_config: Arc<crate::modules::identity::auth::AuthConfig>,
}

impl AuthState {
    pub fn new() -> Self {
        Self {
            auth_config: Arc::new(crate::modules::identity::auth::AuthConfig::default()),
        }
    }
}

/// Extrait l'identité utilisateur depuis le header Authorization (JWT access token).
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
    }))
}

/// Middleware d'authentification requise (rejette si pas de token valide).
///
/// Insère [`AuthUser`] dans les extensions du requête, lisibles par les
/// handlers via l'extracteur [`AuthUser`].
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

/// Extracteur : récupère l'identité authentifiée insérée par le middleware.
///
/// ```ignore
/// async fn handler(State(state): State<AppState>, auth_user: AuthUser) { ... }
/// ```
///
/// Un handler exposé sans passer par [`required_auth_middleware`] (ou sans
/// token) rejettera la requête avec une 401.
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<AuthUser>()
            .cloned()
            .ok_or_else(|| AppError::unauthorized("Authentification requise"))
    }
}

/// Force une permission RBAC côté serveur, route par route.
///
/// À appeler en première ligne de chaque handler protégé :
///
/// ```ignore
/// middleware::enforce_permission(state.pool(), &auth_user, "user:read").await?;
/// ```
///
/// Un utilisateur sans la permission reçoit une 401 explicite
/// « Permission requise : <code> ». Le frontend ne fait que refléter
/// l'autorisation décidée ici, côté serveur.
pub async fn enforce_permission(
    pool: &sqlx::PgPool,
    auth_user: &AuthUser,
    permission_code: &str,
) -> Result<(), AppError> {
    let repo = UserRoleRepository::new(pool.clone());
    let has_perm = repo
        .user_has_permission(auth_user.user_id, permission_code)
        .await?;

    if !has_perm {
        return Err(AppError::unauthorized(format!(
            "Permission requise : {permission_code}"
        )));
    }
    Ok(())
}
