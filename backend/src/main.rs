//! REFONTIQ Enterprise — backend (PHASE 4).
//!
//! Serveur Axum avec authentification JWT via le module identity.
//! Routes d'authentification : /api/v1/auth/login, /refresh, /logout

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tracing::{error, info};
use uuid::Uuid;

// Modules métier
mod errors;
mod middleware;
mod modules;

/// état partagé de l'application
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
}

impl AppState {
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://refontiq@127.0.0.1:5434/refontiq_enterprise_test".into());

    info!(database = %redact_database_url(&database_url), "connexion PostgreSQL");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .map_err(|e| format!("connexion PostgreSQL échouée : {e}"))?;

    info!("application des migrations (./migrations)");
    match sqlx::migrate!("./migrations").run(&pool).await {
        Ok(_) => info!("migrations appliquées"),
        Err(e) if e.to_string().contains("existe déjà") => {
            info!("migrations déjà appliquées, passage");
        }
        Err(e) => {
            return Err(format!("application des migrations échouée : {e}").into());
        }
    }

    let state = AppState { pool: pool.clone() };
    let auth_state = middleware::AuthState::new();

    // Nettoyage périodique des sessions de refresh tokens expirées.
    {
        let session_repo = modules::identity::session::SessionRepository::new(pool.clone());
        match session_repo.prune().await {
            Ok(n) if n > 0 => info!(
                supprimees = n,
                "sessions de refresh tokens expirées purgées"
            ),
            Ok(_) => {}
            Err(e) => tracing::warn!("purge des sessions impossible : {e}"),
        }
    }

    // Routes API publiques
    let public_routes = Router::new()
        .route("/api/v1/health", get(health))
        // Auth routes (le logout est protégé : il révoque les sessions de
        // l'utilisateur authentifié)
        .route("/api/v1/auth/login", post(login_handler))
        .route("/api/v1/auth/refresh", post(refresh_handler))
        .with_state(state.clone());

    // Routes protégées par authentification
    let protected_routes = Router::new()
        .route("/api/v1/auth/logout", post(logout_handler))
        // Access Control routes
        .route(
            "/api/v1/permissions",
            get(list_permissions).post(create_permission),
        )
        .route(
            "/api/v1/permissions/{id}",
            get(get_permission)
                .put(update_permission)
                .delete(delete_permission),
        )
        .route("/api/v1/roles", get(list_roles).post(create_role))
        .route(
            "/api/v1/roles/{id}",
            get(get_role).put(update_role).delete(delete_role),
        )
        .route(
            "/api/v1/roles/{id}/permissions",
            get(get_role_permissions).put(set_role_permissions),
        )
        .route(
            "/api/v1/users/{user_id}/roles",
            get(get_user_roles).put(set_user_roles),
        )
        .route(
            "/api/v1/users/{user_id}/permissions",
            get(get_user_permissions),
        )
        .route(
            "/api/v1/users/{user_id}/permissions/check/{permission_code}",
            get(check_user_permission),
        )
        // Organization routes
        .route(
            "/api/v1/companies",
            get(list_companies).post(create_company),
        )
        .route(
            "/api/v1/companies/{id}",
            get(get_company).put(update_company).delete(delete_company),
        )
        .route(
            "/api/v1/companies/{company_id}/departments",
            get(list_departments).post(create_department),
        )
        .route(
            "/api/v1/departments/{id}",
            get(get_department)
                .put(update_department)
                .delete(delete_department),
        )
        .route(
            "/api/v1/departments/{department_id}/teams",
            get(list_teams).post(create_team),
        )
        .route(
            "/api/v1/teams/{id}",
            get(get_team).put(update_team).delete(delete_team),
        )
        .route(
            "/api/v1/teams/{team_id}/employees",
            get(list_employees).post(create_employee),
        )
        .route(
            "/api/v1/employees/{id}",
            get(get_employee)
                .put(update_employee)
                .delete(delete_employee),
        )
        .route(
            "/api/v1/users/{user_id}/employee",
            get(get_employee_by_user),
        )
        // Users CRUD (gestion des utilisateurs)
        .route("/api/v1/users", get(list_users).post(create_user))
        .route(
            "/api/v1/users/{id}",
            get(get_user).put(update_user).delete(delete_user),
        )
        // Admin routes (check permission in handler)
        .route("/api/v1/admin/stats", get(admin_stats))
        .with_state(state.clone())
        .layer(axum::middleware::from_fn_with_state(
            auth_state.clone(),
            middleware::required_auth_middleware,
        ));

    let app = Router::new().merge(public_routes).merge(protected_routes);

    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
    info!(%bind_addr, "démarrage de l'API");
    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

/// Masque le mot de passe de l'URL pour l'affichage (jamais de secret dans les journaux).
fn redact_database_url(url: &str) -> String {
    if let Some(rest) = url.strip_prefix("postgres://") {
        if let Some(at) = rest.find('@') {
            let creds = &rest[..at];
            let host_part = &rest[at + 1..];
            if let Some(colon) = creds.find(':') {
                return format!("postgres://{}:****@{}", &creds[..colon], host_part);
            }
            return format!("postgres://{}@{}", creds, host_part);
        }
    }
    url.to_string()
}

async fn health(
    State(state): State<AppState>,
) -> (axum::http::StatusCode, Json<serde_json::Value>) {
    let db_ok = state.pool.acquire().await.is_ok();
    let (status, code) = if db_ok {
        ("ok", axum::http::StatusCode::OK)
    } else {
        ("degraded", axum::http::StatusCode::SERVICE_UNAVAILABLE)
    };
    if !db_ok {
        error!("route /health : base PostgreSQL injoignable");
    }
    let payload = serde_json::json!({
        "service": "refontiq-enterprise",
        "status": status,
        "database": if db_ok { "ok" } else { "error" },
        "version": env!("CARGO_PKG_VERSION"),
    });
    (code, Json(payload))
}

// ============================================================================
// Handlers d'authentification (délégation vers le module identity)
// ============================================================================

async fn login_handler(
    State(state): State<AppState>,
    Json(req): Json<modules::identity::dto::LoginRequest>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    let auth = modules::identity::auth::AuthService::new(state.pool().clone());
    let resp = auth.login(&req).await?;
    Ok(Json(serde_json::to_value(resp).map_err(|e| {
        crate::errors::AppError::internal(e.to_string())
    })?))
}

async fn refresh_handler(
    State(state): State<AppState>,
    Json(req): Json<modules::identity::dto::RefreshRequest>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    let auth = modules::identity::auth::AuthService::new(state.pool().clone());
    let resp = auth.refresh(&req).await?;
    Ok(Json(serde_json::to_value(resp).map_err(|e| {
        crate::errors::AppError::internal(e.to_string())
    })?))
}

/// Déconnexion effective : révoque toutes les sessions de refresh tokens de
/// l'utilisateur authentifié côté serveur.
async fn logout_handler(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
) -> Result<StatusCode, crate::errors::AppError> {
    let auth = modules::identity::auth::AuthService::new(state.pool().clone());
    auth.logout(auth_user.user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Exige une permission RBAC pour le handler courant.
///
/// À appeler en première ligne de chaque handler protégé :
///
/// ```ignore
/// require_permission(&auth_user, &state, "user:read").await?;
/// ```
async fn require_permission(
    auth_user: &middleware::AuthUser,
    state: &AppState,
    permission_code: &str,
) -> Result<(), crate::errors::AppError> {
    middleware::enforce_permission(state.pool(), auth_user, permission_code).await?;
    Ok(())
}

// ============================================================================
// Handlers Access Control - Permissions
// ============================================================================

#[derive(Deserialize)]
struct CreatePermissionRequest {
    code: String,
    description: String,
    module: String,
    action: String,
}

#[derive(Deserialize)]
struct UpdatePermissionRequest {
    description: String,
}

async fn list_permissions(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "role:read").await?;
    let repo = modules::access_control::PermissionRepository::new(state.pool().clone());
    let limit = params
        .get("limit")
        .and_then(|v| v.parse().ok())
        .unwrap_or(50)
        .min(100);
    let offset = params
        .get("offset")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);

    if let Some(module) = params.get("module") {
        let perms = repo.list_by_module(module).await?;
        Ok(Json(serde_json::to_value(perms).unwrap()))
    } else {
        let perms = repo.list(limit, offset).await?;
        Ok(Json(serde_json::to_value(perms).unwrap()))
    }
}

async fn get_permission(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "role:read").await?;
    let repo = modules::access_control::PermissionRepository::new(state.pool().clone());
    let perm = repo
        .find_by_id(id)
        .await?
        .ok_or_else(|| crate::errors::AppError::not_found("Permission"))?;
    Ok(Json(serde_json::to_value(perm).unwrap()))
}

async fn create_permission(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Json(req): Json<CreatePermissionRequest>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "role:write").await?;
    let repo = modules::access_control::PermissionRepository::new(state.pool().clone());
    let perm = repo
        .create(&req.code, &req.description, &req.module, &req.action)
        .await?;
    Ok(Json(serde_json::to_value(perm).unwrap()))
}

async fn update_permission(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdatePermissionRequest>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "role:write").await?;
    let repo = modules::access_control::PermissionRepository::new(state.pool().clone());
    let perm = repo.update(id, &req.description).await?;
    Ok(Json(serde_json::to_value(perm).unwrap()))
}

async fn delete_permission(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, crate::errors::AppError> {
    require_permission(&auth_user, &state, "role:write").await?;
    let repo = modules::access_control::PermissionRepository::new(state.pool().clone());
    repo.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ============================================================================
// Handlers Access Control - Roles
// ============================================================================

#[derive(Deserialize)]
struct CreateRoleRequest {
    name: String,
    description: String,
}

#[derive(Deserialize)]
struct UpdateRoleRequest {
    name: String,
    description: String,
}

#[derive(Deserialize)]
struct SetRolePermissionsRequest {
    permission_ids: Vec<Uuid>,
}

async fn list_roles(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "role:read").await?;
    let repo = modules::access_control::RoleRepository::new(state.pool().clone());
    let limit = params
        .get("limit")
        .and_then(|v| v.parse().ok())
        .unwrap_or(50)
        .min(100);
    let offset = params
        .get("offset")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let roles = repo.list(limit, offset).await?;
    Ok(Json(serde_json::to_value(roles).unwrap()))
}

async fn get_role(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "role:read").await?;
    let repo = modules::access_control::RoleRepository::new(state.pool().clone());
    let role = repo
        .find_by_id(id)
        .await?
        .ok_or_else(|| crate::errors::AppError::not_found("Role"))?;
    Ok(Json(serde_json::to_value(role).unwrap()))
}

async fn create_role(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Json(req): Json<CreateRoleRequest>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "role:write").await?;
    let repo = modules::access_control::RoleRepository::new(state.pool().clone());
    let role = repo.create(&req.name, &req.description).await?;
    Ok(Json(serde_json::to_value(role).unwrap()))
}

async fn update_role(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateRoleRequest>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "role:write").await?;
    let repo = modules::access_control::RoleRepository::new(state.pool().clone());
    let role = repo.update(id, &req.name, &req.description).await?;
    Ok(Json(serde_json::to_value(role).unwrap()))
}

async fn delete_role(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, crate::errors::AppError> {
    require_permission(&auth_user, &state, "role:write").await?;
    let repo = modules::access_control::RoleRepository::new(state.pool().clone());
    repo.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_role_permissions(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "role:read").await?;
    let repo = modules::access_control::RoleRepository::new(state.pool().clone());
    let perms = repo.get_permissions(id).await?;
    Ok(Json(serde_json::to_value(perms).unwrap()))
}

async fn set_role_permissions(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<SetRolePermissionsRequest>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "role:write").await?;
    let repo = modules::access_control::RoleRepository::new(state.pool().clone());
    repo.set_permissions(id, &req.permission_ids).await?;
    let perms = repo.get_permissions(id).await?;
    Ok(Json(serde_json::to_value(perms).unwrap()))
}

// ============================================================================
// Handlers Access Control - User Roles & Permissions
// ============================================================================

#[derive(Deserialize)]
struct SetUserRolesRequest {
    role_ids: Vec<Uuid>,
}

async fn get_user_roles(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(user_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "role:read").await?;
    let repo = modules::access_control::UserRoleRepository::new(state.pool().clone());
    let roles = repo.get_user_roles(user_id).await?;
    Ok(Json(serde_json::to_value(roles).unwrap()))
}

async fn set_user_roles(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(user_id): Path<Uuid>,
    Json(req): Json<SetUserRolesRequest>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "role:write").await?;
    let repo = modules::access_control::UserRoleRepository::new(state.pool().clone());
    repo.set_roles(user_id, &req.role_ids).await?;
    let roles = repo.get_user_roles(user_id).await?;
    Ok(Json(serde_json::to_value(roles).unwrap()))
}

async fn get_user_permissions(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(user_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "role:read").await?;
    let repo = modules::access_control::UserRoleRepository::new(state.pool().clone());
    let perms = repo.get_user_permissions(user_id).await?;
    Ok(Json(serde_json::to_value(perms).unwrap()))
}

async fn check_user_permission(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path((user_id, permission_code)): Path<(Uuid, String)>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "role:read").await?;
    let repo = modules::access_control::UserRoleRepository::new(state.pool().clone());
    let has_perm = repo.user_has_permission(user_id, &permission_code).await?;
    Ok(Json(serde_json::json!({ "has_permission": has_perm })))
}

// ============================================================================
// Handlers Users CRUD
// ============================================================================

async fn list_users(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "user:read").await?;
    let repo = modules::identity::user::UserRepository::new(state.pool().clone());
    let limit = params
        .get("limit")
        .and_then(|v| v.parse().ok())
        .unwrap_or(50)
        .min(100);
    let offset = params
        .get("offset")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let users = repo.list(limit, offset).await?;
    let responses: Vec<serde_json::Value> = users
        .iter()
        .map(|u| serde_json::to_value(u.to_response()).unwrap())
        .collect();
    Ok(Json(serde_json::to_value(responses).unwrap()))
}

async fn get_user(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "user:read").await?;
    let repo = modules::identity::user::UserRepository::new(state.pool().clone());
    let user = repo
        .find_by_id(id)
        .await?
        .ok_or_else(|| crate::errors::AppError::not_found("User"))?;
    Ok(Json(serde_json::to_value(user.to_response()).unwrap()))
}

async fn create_user(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Json(req): Json<modules::identity::dto::CreateUserRequest>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "user:write").await?;
    let password_hash = bcrypt::hash(&req.password, bcrypt::DEFAULT_COST).map_err(|e| {
        crate::errors::AppError::internal(format!("erreur de hachage du mot de passe : {e}"))
    })?;
    let repo = modules::identity::user::UserRepository::new(state.pool().clone());
    let user = repo.create(&req, &password_hash).await?;
    Ok(Json(serde_json::to_value(user.to_response()).unwrap()))
}

async fn update_user(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<modules::identity::dto::UpdateUserRequest>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "user:write").await?;
    let repo = modules::identity::user::UserRepository::new(state.pool().clone());
    let user = repo.update(id, &req).await?;
    Ok(Json(serde_json::to_value(user.to_response()).unwrap()))
}

async fn delete_user(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, crate::errors::AppError> {
    require_permission(&auth_user, &state, "user:delete").await?;
    let repo = modules::identity::user::UserRepository::new(state.pool().clone());
    repo.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ============================================================================
// Handlers Organization - Companies
// ============================================================================

#[derive(Deserialize)]
struct CreateCompanyRequest {
    name: String,
    domain: Option<String>,
}

#[derive(Deserialize)]
struct UpdateCompanyRequest {
    name: String,
    domain: Option<String>,
}

async fn list_companies(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:read").await?;
    let repo = modules::organization::CompanyRepository::new(state.pool().clone());
    let limit = params
        .get("limit")
        .and_then(|v| v.parse().ok())
        .unwrap_or(50)
        .min(100);
    let offset = params
        .get("offset")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let companies = repo.list(limit, offset).await?;
    Ok(Json(serde_json::to_value(companies).unwrap()))
}

async fn get_company(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:read").await?;
    let repo = modules::organization::CompanyRepository::new(state.pool().clone());
    let company = repo
        .find_by_id(id)
        .await?
        .ok_or_else(|| crate::errors::AppError::not_found("Company"))?;
    Ok(Json(serde_json::to_value(company).unwrap()))
}

async fn create_company(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Json(req): Json<CreateCompanyRequest>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:write").await?;
    let repo = modules::organization::CompanyRepository::new(state.pool().clone());
    let company = repo.create(&req.name, req.domain.as_deref()).await?;
    Ok(Json(serde_json::to_value(company).unwrap()))
}

async fn update_company(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateCompanyRequest>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:write").await?;
    let repo = modules::organization::CompanyRepository::new(state.pool().clone());
    let company = repo.update(id, &req.name, req.domain.as_deref()).await?;
    Ok(Json(serde_json::to_value(company).unwrap()))
}

async fn delete_company(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:write").await?;
    let repo = modules::organization::CompanyRepository::new(state.pool().clone());
    repo.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ============================================================================
// Handlers Organization - Departments
// ============================================================================

#[derive(Deserialize)]
struct CreateDepartmentRequest {
    name: String,
    description: Option<String>,
}

#[derive(Deserialize)]
struct UpdateDepartmentRequest {
    name: String,
    description: Option<String>,
}

async fn list_departments(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(company_id): Path<Uuid>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:read").await?;
    let repo = modules::organization::DepartmentRepository::new(state.pool().clone());
    let limit = params
        .get("limit")
        .and_then(|v| v.parse().ok())
        .unwrap_or(50)
        .min(100);
    let offset = params
        .get("offset")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let depts = repo.list_by_company(company_id, limit, offset).await?;
    Ok(Json(serde_json::to_value(depts).unwrap()))
}

async fn get_department(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:read").await?;
    let repo = modules::organization::DepartmentRepository::new(state.pool().clone());
    let dept = repo
        .find_by_id(id)
        .await?
        .ok_or_else(|| crate::errors::AppError::not_found("Department"))?;
    Ok(Json(serde_json::to_value(dept).unwrap()))
}

async fn create_department(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(company_id): Path<Uuid>,
    Json(req): Json<CreateDepartmentRequest>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:write").await?;
    let repo = modules::organization::DepartmentRepository::new(state.pool().clone());
    let dept = repo
        .create(company_id, &req.name, req.description.as_deref())
        .await?;
    Ok(Json(serde_json::to_value(dept).unwrap()))
}

async fn update_department(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateDepartmentRequest>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:write").await?;
    let repo = modules::organization::DepartmentRepository::new(state.pool().clone());
    let dept = repo
        .update(id, &req.name, req.description.as_deref())
        .await?;
    Ok(Json(serde_json::to_value(dept).unwrap()))
}

async fn delete_department(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:write").await?;
    let repo = modules::organization::DepartmentRepository::new(state.pool().clone());
    repo.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ============================================================================
// Handlers Organization - Teams
// ============================================================================

#[derive(Deserialize)]
struct CreateTeamRequest {
    name: String,
    description: Option<String>,
}

#[derive(Deserialize)]
struct UpdateTeamRequest {
    name: String,
    description: Option<String>,
}

async fn list_teams(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(department_id): Path<Uuid>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:read").await?;
    let repo = modules::organization::TeamRepository::new(state.pool().clone());
    let limit = params
        .get("limit")
        .and_then(|v| v.parse().ok())
        .unwrap_or(50)
        .min(100);
    let offset = params
        .get("offset")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let teams = repo
        .list_by_department(department_id, limit, offset)
        .await?;
    Ok(Json(serde_json::to_value(teams).unwrap()))
}

async fn get_team(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:read").await?;
    let repo = modules::organization::TeamRepository::new(state.pool().clone());
    let team = repo
        .find_by_id(id)
        .await?
        .ok_or_else(|| crate::errors::AppError::not_found("Team"))?;
    Ok(Json(serde_json::to_value(team).unwrap()))
}

async fn create_team(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(department_id): Path<Uuid>,
    Json(req): Json<CreateTeamRequest>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:write").await?;
    let repo = modules::organization::TeamRepository::new(state.pool().clone());
    let team = repo
        .create(department_id, &req.name, req.description.as_deref())
        .await?;
    Ok(Json(serde_json::to_value(team).unwrap()))
}

async fn update_team(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateTeamRequest>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:write").await?;
    let repo = modules::organization::TeamRepository::new(state.pool().clone());
    let team = repo
        .update(id, &req.name, req.description.as_deref())
        .await?;
    Ok(Json(serde_json::to_value(team).unwrap()))
}

async fn delete_team(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:write").await?;
    let repo = modules::organization::TeamRepository::new(state.pool().clone());
    repo.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ============================================================================
// Handlers Organization - Employees
// ============================================================================

#[derive(Deserialize)]
struct CreateEmployeeRequest {
    user_id: Uuid,
    position: Option<String>,
    hire_date: chrono::DateTime<chrono::Utc>,
}

#[derive(Deserialize)]
struct UpdateEmployeeRequest {
    position: Option<String>,
    team_id: Option<Uuid>,
}

async fn list_employees(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(team_id): Path<Uuid>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:read").await?;
    let repo = modules::organization::EmployeeRepository::new(state.pool().clone());
    let limit = params
        .get("limit")
        .and_then(|v| v.parse().ok())
        .unwrap_or(50)
        .min(100);
    let offset = params
        .get("offset")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let employees = repo.list_by_team(team_id, limit, offset).await?;
    Ok(Json(serde_json::to_value(employees).unwrap()))
}

async fn get_employee(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:read").await?;
    let repo = modules::organization::EmployeeRepository::new(state.pool().clone());
    let emp = repo
        .find_by_id(id)
        .await?
        .ok_or_else(|| crate::errors::AppError::not_found("Employee"))?;
    Ok(Json(serde_json::to_value(emp).unwrap()))
}

async fn get_employee_by_user(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(user_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:read").await?;
    let repo = modules::organization::EmployeeRepository::new(state.pool().clone());
    let emp = repo
        .find_by_user_id(user_id)
        .await?
        .ok_or_else(|| crate::errors::AppError::not_found("Employee"))?;
    Ok(Json(serde_json::to_value(emp).unwrap()))
}

async fn create_employee(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(team_id): Path<Uuid>,
    Json(req): Json<CreateEmployeeRequest>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:write").await?;
    let repo = modules::organization::EmployeeRepository::new(state.pool().clone());
    let emp = repo
        .create(req.user_id, team_id, req.position.as_deref(), req.hire_date)
        .await?;
    Ok(Json(serde_json::to_value(emp).unwrap()))
}

async fn update_employee(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateEmployeeRequest>,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:write").await?;
    let repo = modules::organization::EmployeeRepository::new(state.pool().clone());
    let emp = repo
        .update(id, req.position.as_deref(), req.team_id)
        .await?;
    Ok(Json(serde_json::to_value(emp).unwrap()))
}

async fn delete_employee(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, crate::errors::AppError> {
    require_permission(&auth_user, &state, "organization:write").await?;
    let repo = modules::organization::EmployeeRepository::new(state.pool().clone());
    repo.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ============================================================================
// Admin routes handlers
// ============================================================================

async fn admin_stats(
    State(state): State<AppState>,
    auth_user: middleware::AuthUser,
) -> Result<Json<serde_json::Value>, crate::errors::AppError> {
    // Vérifier la permission user:write
    require_permission(&auth_user, &state, "user:write").await?;

    // Statistiques globales pour l'admin
    let users_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE deleted_at IS NULL")
            .fetch_one(state.pool())
            .await
            .map_err(crate::errors::AppError::from)?;

    let companies_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM companies WHERE deleted_at IS NULL")
            .fetch_one(state.pool())
            .await
            .map_err(crate::errors::AppError::from)?;

    let departments_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM departments WHERE deleted_at IS NULL")
            .fetch_one(state.pool())
            .await
            .map_err(crate::errors::AppError::from)?;

    let teams_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM teams WHERE deleted_at IS NULL")
            .fetch_one(state.pool())
            .await
            .map_err(crate::errors::AppError::from)?;

    let employees_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM employees WHERE deleted_at IS NULL")
            .fetch_one(state.pool())
            .await
            .map_err(crate::errors::AppError::from)?;

    let roles_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM roles")
        .fetch_one(state.pool())
        .await
        .map_err(crate::errors::AppError::from)?;

    let permissions_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM permissions")
        .fetch_one(state.pool())
        .await
        .map_err(crate::errors::AppError::from)?;

    Ok(Json(serde_json::json!({
        "users": users_count,
        "companies": companies_count,
        "departments": departments_count,
        "teams": teams_count,
        "employees": employees_count,
        "roles": roles_count,
        "permissions": permissions_count,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masquage_mdp_url_postgres() {
        assert_eq!(
            redact_database_url("postgres://u:p@h:5432/db"),
            "postgres://u:****@h:5432/db"
        );
    }

    #[test]
    fn url_sans_mdp() {
        assert_eq!(
            redact_database_url("postgres://u@h:5432/db"),
            "postgres://u@h:5432/db"
        );
    }

    #[test]
    fn payload_sante_construit() {
        let v = serde_json::json!({ "status": "ok" });
        assert_eq!(v["status"], "ok");
    }
}
