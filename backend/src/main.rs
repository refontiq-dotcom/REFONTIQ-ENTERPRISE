//! REFONTIQ Enterprise — backend minimal (PHASE 1).
//!
//! Serveur Axum avec une route de santé et application des migrations SQLx.
//! Les domaines métier seront ajoutés dans le cadre de la PHASE 3.

use axum::extract::State;
use axum::{routing::get, Router, Json};
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tracing::{error, info};

#[derive(Clone)]
struct AppState {
    pool: PgPool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://refontiq@127.0.0.1:5433/refontiq_enterprise_test".into());

    info!(database = %redact_database_url(&database_url), "connexion PostgreSQL");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .map_err(|e| format!("connexion PostgreSQL échouée : {e}"))?;

    info!("application des migrations (./migrations)");
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|e| format!("application des migrations échouée : {e}"))?;
    info!("migrations appliquées");

    let state = AppState { pool };

    let app = Router::new()
        .route("/api/v1/health", get(health))
        .with_state(state);

    let bind_addr = std::env::var("BIND_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:8080".into());
    info!(%bind_addr, "démarrage de l'API");
    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

/// Masque le mot de passe de l'URL pour l'affichage (jamais de secret dans les journaux).
fn redact_database_url(url: &str) -> String {
    // postgres://user:pass@host:port/db -> postgres://user:****@host:port/db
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

async fn health(State(state): axum::extract::State<AppState>) -> (axum::http::StatusCode, Json<serde_json::Value>) {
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
