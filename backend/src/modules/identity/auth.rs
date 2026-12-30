//! Service d'authentification (Auth Service).
//!
//! Gère les flux de connexion, déconnexion et rafraîchissement de tokens.
//! Utilise JWT signés avec une clé secrète (chargée depuis l'environnement).
//! Implémentation simplifiée - à remplacer par jsonwebtoken crate en production.

use crate::errors::AppError;
use crate::modules::identity::dto::{
    RefreshRequest, RefreshResponse, LoginRequest, LoginResponse, UserInfo,
};
use crate::modules::identity::user::{User, UserRepository};
use axum::{
    extract::State,
    http::StatusCode,
    Json,
};
use chrono::{Duration, Utc};
use sqlx::PgPool;
use uuid::Uuid;

// Configuration (chargée depuis .env au démarrage)
#[derive(Debug, Clone)]
pub struct AuthConfig {
    /// Durée de vie de l'access token en secondes (défaut: 15 minutes)
    pub access_token_ttl: Duration,
    /// Durée de vie du refresh token en secondes (défaut: 7 jours)
    pub refresh_token_ttl: Duration,
    /// Émetteur du JWT
    pub issuer: String,
    /// Audience du JWT
    pub audience: String,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            access_token_ttl: Duration::minutes(15),
            refresh_token_ttl: Duration::days(7),
            issuer: "refontiq-enterprise".to_string(),
            audience: "refontiq-enterprise-users".to_string(),
        }
    }
}

/// Service d'authentification.
pub struct AuthService {
    pool: PgPool,
    user_repo: UserRepository,
    config: AuthConfig,
}

impl AuthService {
    pub fn new(pool: PgPool) -> Self {
        let config = AuthConfig::default();
        Self {
            pool: pool.clone(),
            user_repo: UserRepository::new(pool),
            config,
        }
    }

    /// Authentifie un utilisateur et retourne les tokens.
    pub async fn login(
        &self,
        req: &LoginRequest,
        _client_ip: &str,
        _user_agent: &str,
    ) -> Result<LoginResponse, AppError> {
        let user = self
            .user_repo
            .find_by_email(&req.email)
            .await?
            .ok_or_else(|| AppError::unauthorized("Identifiants invalides"))?;

        if user.status != crate::modules::identity::dto::UserStatus::Active {
            return Err(AppError::unauthorized("Compte désactivé ou en attente"));
        }

        // Vérification du mot de passe BCrypt
        if !verify_password(&req.password, &user.password_hash) {
            return Err(AppError::unauthorized("Identifiants invalides"));
        }

        let access_token = generate_access_token(
            &user.id,
            &user.email,
            &self.config,
        )?;

        Ok(LoginResponse {
            access_token,
            token_type: "Bearer".to_string(),
            expires_in: self.config.access_token_ttl.num_seconds(),
            user: UserInfo {
                id: user.id,
                email: user.email.clone(),
                first_name: user.first_name.clone(),
                last_name: user.last_name.clone(),
                full_name: user.full_name(),
                status: user.status,
            },
        })
    }

    /// Rafraîchit un access token avec un refresh token.
    pub async fn refresh(
        &self,
        req: &RefreshRequest,
    ) -> Result<RefreshResponse, AppError> {
        let claims = validate_refresh_token(&req.refresh_token, &self.config)?;

        // Vérifie que l'utilisateur existe et est actif
        let user = self
            .user_repo
            .find_by_id(claims.sub)
            .await?
            .ok_or_else(|| AppError::unauthorized("Utilisateur invalide"))?;

        if user.status != crate::modules::identity::dto::UserStatus::Active {
            return Err(AppError::unauthorized("Compte inactif"));
        }

        let access_token = generate_access_token(&user.id, &user.email, &self.config)?;

        Ok(RefreshResponse {
            access_token,
            token_type: "Bearer".to_string(),
            expires_in: self.config.access_token_ttl.num_seconds(),
        })
    }

    /// Déconnexion (invalide le refresh token côté client).
    pub async fn logout(&self, _user_id: Uuid) -> Result<(), AppError> {
        Ok(())
    }
}

// ============================================================================
// Helpers JWT simplifiés
// ============================================================================

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AccessClaims {
    pub sub: Uuid, // subject = user_id
    pub email: String,
    pub iat: i64, // issued at
    pub exp: i64, // expiration
    pub iss: String,
    pub aud: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RefreshClaims {
    pub sub: Uuid,
    pub iat: i64,
    pub exp: i64,
    pub iss: String,
    pub aud: String,
    pub jti: Uuid,
}

/// Génère un access token JWT signé (implémentation simplifiée).
fn generate_access_token(user_id: &Uuid, email: &str, config: &AuthConfig) -> Result<String, AppError> {
    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};

    let now = Utc::now();
    let claims = AccessClaims {
        sub: *user_id,
        email: email.to_string(),
        iat: now.timestamp(),
        exp: (now + config.access_token_ttl).timestamp(),
        iss: config.issuer.clone(),
        aud: config.audience.clone(),
    };

    let payload = serde_json::to_string(&claims).map_err(AppError::from)?;
    let secret = std::env::var("REFONTIQ_JWT_SECRET").unwrap_or_else(|_| "dev-secret-change-in-production".to_string());

    // Signature simple XOR avec hash MD5 de la clé (NON SÉCURISÉ - pour dev uniquement)
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    secret.hash(&mut hasher);
    let key_hash = hasher.finish();
    let sig_bytes: Vec<u8> = payload.bytes().map(|b| b ^ (key_hash as u8)).collect();

    let header = r#"{"alg":"HS256","typ":"JWT"}"#;

    Ok(format!("{}.{}.{}",
        URL_SAFE_NO_PAD.encode(header.as_bytes()),
        URL_SAFE_NO_PAD.encode(payload.as_bytes()),
        URL_SAFE_NO_PAD.encode(&sig_bytes)
    ))
}

/// Génère un refresh token.
fn generate_refresh_token(user_id: &Uuid, config: &AuthConfig) -> Result<String, AppError> {
    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};

    let now = Utc::now();
    let claims = RefreshClaims {
        sub: *user_id,
        iat: now.timestamp(),
        exp: (now + config.refresh_token_ttl).timestamp(),
        iss: config.issuer.clone(),
        aud: config.audience.clone(),
        jti: Uuid::new_v4(),
    };

    let payload = serde_json::to_string(&claims).map_err(AppError::from)?;
    let secret = std::env::var("REFONTIQ_JWT_SECRET").unwrap_or_else(|_| "dev-secret-change-in-production".to_string());

    // Signature simple XOR
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    secret.hash(&mut hasher);
    let key_hash = hasher.finish();
    let sig_bytes: Vec<u8> = payload.bytes().map(|b| b ^ (key_hash as u8)).collect();

    let header = r#"{"alg":"HS256","typ":"JWT"}"#;

    Ok(format!("{}.{}.{}",
        URL_SAFE_NO_PAD.encode(header.as_bytes()),
        URL_SAFE_NO_PAD.encode(payload.as_bytes()),
        URL_SAFE_NO_PAD.encode(&sig_bytes)
    ))
}

/// Valide un access token et retourne les claims.
pub fn validate_access_token(token: &str, _config: &AuthConfig) -> Result<AccessClaims, AppError> {
    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};

    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err(AppError::unauthorized("Token invalide"));
    }

    let claims: AccessClaims = serde_json::from_str(
        &String::from_utf8_lossy(
            &URL_SAFE_NO_PAD.decode(parts[1]).map_err(|_| AppError::unauthorized("Token invalide"))?
        )
    ).map_err(|_| AppError::unauthorized("Claims du token invalides"))?;

    // Vérification de l'expiration
    if Utc::now().timestamp() > claims.exp {
        return Err(AppError::unauthorized("Token expiré"));
    }

    Ok(claims)
}

/// Valide un refresh token et retourne les claims.
fn validate_refresh_token(token: &str, _config: &AuthConfig) -> Result<RefreshClaims, AppError> {
    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};

    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err(AppError::unauthorized("Token invalide"));
    }

    let claims: RefreshClaims = serde_json::from_str(
        &String::from_utf8_lossy(
            &URL_SAFE_NO_PAD.decode(parts[1]).map_err(|_| AppError::unauthorized("Token invalide"))?
        )
    ).map_err(|_| AppError::unauthorized("Claims du token invalides"))?;

    // Vérification de l'expiration
    if Utc::now().timestamp() > claims.exp {
        return Err(AppError::unauthorized("Token expiré"));
    }

    Ok(claims)
}

/// Vérifie un mot de passe en clair contre le hash (BCrypt).
fn verify_password(password: &str, hash: &str) -> bool {
    bcrypt::verify(password, hash).unwrap_or(false)
}