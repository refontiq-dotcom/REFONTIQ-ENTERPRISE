//! Tests d'intégration pour l'authentification (login, refresh, logout, rotation, révocation).
//!
//! Utilise `sqlx::test` pour créer une base de données temporaire par test.

use refontiq_enterprise::modules::identity::auth::AuthService;
use refontiq_enterprise::modules::identity::dto::{LoginRequest, RefreshRequest};
use refontiq_enterprise::modules::identity::session::{RotateOutcome, SessionRepository};
use sqlx::{PgPool, migrate::Migrator};
use uuid::Uuid;

/// Applique les migrations sur le pool de test.
async fn setup_db(pool: &PgPool) {
    static MIGRATOR: Migrator = sqlx::migrate!("./migrations");
    MIGRATOR.run(pool).await.unwrap();
}

/// Crée un utilisateur de test actif.
async fn create_test_user(pool: &PgPool, email: &str, password: &str) -> Uuid {
    let password_hash = bcrypt::hash(password, bcrypt::DEFAULT_COST).unwrap();
    let user_id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO users (id, email, password_hash, first_name, last_name, status, created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5, 'active', NOW(), NOW())
        "#,
    )
    .bind(user_id)
    .bind(email)
    .bind(password_hash)
    .bind("Test")
    .bind("User")
    .execute(pool)
    .await
    .unwrap();
    user_id
}

#[sqlx::test(migrations = "./migrations")]
async fn test_login_emits_access_and_refresh_tokens(pool: PgPool) {
    setup_db(&pool).await;
    create_test_user(&pool, "test@example.com", "password123").await;

    let auth = AuthService::new(pool.clone());
    let req = LoginRequest {
        email: "test@example.com".into(),
        password: "password123".into(),
    };

    let resp = auth.login(&req).await.unwrap();

    // Vérifie la structure de la réponse
    assert!(!resp.access_token.is_empty(), "access_token ne doit pas être vide");
    assert!(!resp.refresh_token.is_empty(), "refresh_token ne doit pas être vide");
    assert_eq!(resp.token_type, "Bearer");
    assert_eq!(resp.expires_in, 15 * 60); // 15 minutes par défaut
    assert_eq!(resp.user.email, "test@example.com");
    assert_eq!(resp.user.first_name, Some("Test".into()));
    assert_eq!(resp.user.last_name, Some("User".into()));
}

#[sqlx::test(migrations = "./migrations")]
async fn test_refresh_rotates_refresh_token(pool: PgPool) {
    setup_db(&pool).await;
    create_test_user(&pool, "refresh@example.com", "password123").await;

    let auth = AuthService::new(pool.clone());
    let login_req = LoginRequest {
        email: "refresh@example.com".into(),
        password: "password123".into(),
    };
    let login_resp = auth.login(&login_req).await.unwrap();

    // Premier refresh
    let refresh_req = RefreshRequest {
        refresh_token: login_resp.refresh_token.clone(),
    };
    let refresh_resp1 = auth.refresh(&refresh_req).await.unwrap();

    assert!(!refresh_resp1.access_token.is_empty());
    assert!(!refresh_resp1.refresh_token.is_empty());
    assert_ne!(
        refresh_resp1.refresh_token,
        login_resp.refresh_token,
        "Le refresh token doit être roté (différent de l'original)"
    );
    assert_ne!(
        refresh_resp1.access_token,
        login_resp.access_token,
        "L'access token doit être nouveau"
    );

    // L'ancien refresh token ne doit plus fonctionner (révoqué)
    let old_refresh_req = RefreshRequest {
        refresh_token: login_resp.refresh_token,
    };
    let old_result = auth.refresh(&old_refresh_req).await;
    assert!(old_result.is_err(), "L'ancien refresh token doit être rejeté (révoqué)");
}

#[sqlx::test(migrations = "./migrations")]
async fn test_reused_refresh_token_revokes_all_sessions(pool: PgPool) {
    setup_db(&pool).await;
    let _user_id = create_test_user(&pool, "reuse@example.com", "password123").await;

    let auth = AuthService::new(pool.clone());
    let login_req = LoginRequest {
        email: "reuse@example.com".into(),
        password: "password123".into(),
    };
    let login_resp = auth.login(&login_req).await.unwrap();

    // Premier refresh (légitime)
    let refresh_req1 = RefreshRequest {
        refresh_token: login_resp.refresh_token.clone(),
    };
    let refresh_resp1 = auth.refresh(&refresh_req1).await.unwrap();

    // Deuxième refresh avec le PREMIER refresh token (déjà révoqué) — simule un vol de jeton
    let reused_req = RefreshRequest {
        refresh_token: login_resp.refresh_token.clone(),
    };
    let reused_result = auth.refresh(&reused_req).await;
    assert!(
        reused_result.is_err(),
        "La réutilisation d'un jeton révoqué doit échouer"
    );

    // Le refresh token légitime (du premier refresh) ne doit plus fonctionner non plus
    // car toutes les sessions ont été révoquées
    let legit_req = RefreshRequest {
        refresh_token: refresh_resp1.refresh_token.clone(),
    };
    let legit_result = auth.refresh(&legit_req).await;
    assert!(
        legit_result.is_err(),
        "Toutes les sessions doivent être révoquées après détection de réutilisation"
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn test_logout_revokes_all_sessions(pool: PgPool) {
    setup_db(&pool).await;
    let user_id = create_test_user(&pool, "logout@example.com", "password123").await;

    let auth = AuthService::new(pool.clone());
    let login_req = LoginRequest {
        email: "logout@example.com".into(),
        password: "password123".into(),
    };
    let login_resp = auth.login(&login_req).await.unwrap();

    // Faire un refresh pour avoir une session en plus
    let refresh_req = RefreshRequest {
        refresh_token: login_resp.refresh_token.clone(),
    };
    let _refresh_resp = auth.refresh(&refresh_req).await.unwrap();

    // Logout — révoque toutes les sessions
    auth.logout(user_id).await.unwrap();

    // Le refresh token ne doit plus fonctionner
    let logout_check = RefreshRequest {
        refresh_token: login_resp.refresh_token,
    };
    let result = auth.refresh(&logout_check).await;
    assert!(result.is_err(), "Après logout, le refresh token doit être rejeté");

    // Vérifier en base que toutes les sessions sont révoquées
    let session_repo = SessionRepository::new(pool.clone());
    let active_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM refresh_token_sessions WHERE user_id = $1 AND revoked_at IS NULL",
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(active_count, 0, "Aucune session active après logout");
}

#[sqlx::test(migrations = "./migrations")]
async fn test_login_rejects_inactive_user(pool: PgPool) {
    setup_db(&pool).await;
    let password_hash = bcrypt::hash("password123", bcrypt::DEFAULT_COST).unwrap();
    let user_id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO users (id, email, password_hash, first_name, last_name, status, created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5, 'inactive', NOW(), NOW())
        "#,
    )
    .bind(user_id)
    .bind("inactive@example.com")
    .bind(password_hash)
    .bind("Test")
    .bind("User")
    .execute(&pool)
    .await
    .unwrap();

    let auth = AuthService::new(pool.clone());
    let req = LoginRequest {
        email: "inactive@example.com".into(),
        password: "password123".into(),
    };

    let result = auth.login(&req).await;
    assert!(result.is_err(), "Un utilisateur inactif ne doit pas pouvoir se connecter");
}

#[sqlx::test(migrations = "./migrations")]
async fn test_login_rejects_wrong_password(pool: PgPool) {
    setup_db(&pool).await;
    create_test_user(&pool, "wrongpass@example.com", "password123").await;

    let auth = AuthService::new(pool.clone());
    let req = LoginRequest {
        email: "wrongpass@example.com".into(),
        password: "mauvais_mot_de_passe".into(),
    };

    let result = auth.login(&req).await;
    assert!(result.is_err(), "Mauvais mot de passe doit être rejeté");
}

#[sqlx::test(migrations = "./migrations")]
async fn test_multiple_refreshes_sequential(pool: PgPool) {
    setup_db(&pool).await;
    create_test_user(&pool, "sequential@example.com", "password123").await;

    let auth = AuthService::new(pool.clone());
    let login_req = LoginRequest {
        email: "sequential@example.com".into(),
        password: "password123".into(),
    };
    let mut current_refresh = auth.login(&login_req).await.unwrap().refresh_token;

    // Effectuer 5 refreshs séquentiels
    for i in 0..5 {
        let refresh_req = RefreshRequest {
            refresh_token: current_refresh.clone(),
        };
        let resp = auth.refresh(&refresh_req).await.unwrap();
        assert!(
            !resp.access_token.is_empty() && !resp.refresh_token.is_empty(),
            "Refresh #{} doit réussir",
            i + 1
        );
        // Vérifier que le nouveau refresh token est différent
        assert_ne!(resp.refresh_token, current_refresh);
        current_refresh = resp.refresh_token;
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn test_session_repository_rotate_outcomes(pool: PgPool) {
    setup_db(&pool).await;
    let user_id = create_test_user(&pool, "sessionrepo@example.com", "password123").await;

    let session_repo = SessionRepository::new(pool.clone());
    let jti1 = Uuid::new_v4();
    let jti2 = Uuid::new_v4();
    let expires = chrono::Utc::now() + chrono::Duration::days(7);

    // Première insertion
    session_repo.record(user_id, jti1, expires).await.unwrap();

    // Rotation valide
    let outcome = session_repo.rotate(jti1, jti2, user_id, expires).await.unwrap();
    assert_eq!(outcome, RotateOutcome::Ok);

    // Tentative de rotation sur le même jti1 (déjà révoqué) -> Reused
    let jti3 = Uuid::new_v4();
    let outcome = session_repo.rotate(jti1, jti3, user_id, expires).await.unwrap();
    assert_eq!(outcome, RotateOutcome::Reused);

    // Rotation sur un jti inexistant -> Unknown
    let unknown_jti = Uuid::new_v4();
    let jti4 = Uuid::new_v4();
    let outcome = session_repo.rotate(unknown_jti, jti4, user_id, expires).await.unwrap();
    assert_eq!(outcome, RotateOutcome::Unknown);
}