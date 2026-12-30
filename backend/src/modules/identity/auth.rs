//! Service d'authentification et gestion des jetons.
//!
//! - Jetons signés en HS256 via `jsonwebtoken` ; la clé provient de
//!   `REFONTIQ_JWT_SECRET` (obligatoire, au moins 32 octets).
//! - Claim `typ` explicite : `access` pour les access tokens, `refresh` pour les
//!   refresh tokens ; un jeton de mauvais type est rejeté.
//! - Rotation des refresh tokens : chaque `/auth/refresh` révoque l'ancienne
//!   session et enregistre la nouvelle ; la réutilisation d'un jeton révoqué
//!   révoque toutes les sessions de l'utilisateur (détention par un tiers).
//! - Déconnexion effective : `logout` révoque toutes les sessions de l'utilisateur.

use crate::errors::AppError;
use crate::modules::identity::dto::{
    LoginRequest, LoginResponse, RefreshRequest, RefreshResponse, UserInfo,
};
use crate::modules::identity::session::{RotateOutcome, SessionRepository};
use crate::modules::identity::user::{User, UserRepository};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

const SECRET_MIN_LEN: usize = 32;

#[derive(Debug, Clone)]
pub struct AuthConfig {
    pub access_token_ttl: Duration,
    pub refresh_token_ttl: Duration,
    pub issuer: String,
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

pub struct AuthService {
    user_repo: UserRepository,
    session_repo: SessionRepository,
    config: AuthConfig,
}

impl AuthService {
    pub fn new(pool: PgPool) -> Self {
        Self {
            user_repo: UserRepository::new(pool.clone()),
            session_repo: SessionRepository::new(pool),
            config: AuthConfig::default(),
        }
    }

    pub async fn get_user_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        self.user_repo.find_by_email(email).await
    }

    /// Connexion complète : vérifie les identifiants, l'état du compte et émet
    /// une paire de jetons (access + refresh) avec enregistrement de la session.
    pub async fn login(&self, req: &LoginRequest) -> Result<LoginResponse, AppError> {
        let user = self
            .get_user_by_email(&req.email)
            .await?
            .ok_or_else(|| AppError::unauthorized("Identifiants invalides"))?;

        if user.status != crate::modules::identity::dto::UserStatus::Active {
            return Err(AppError::unauthorized("Compte inactif"));
        }

        if !verify_password(&req.password, &user.password_hash) {
            return Err(AppError::unauthorized("Identifiants invalides"));
        }

        let (access_token, refresh_token) = self.issue_tokens(&user).await?;

        let full_name = user.full_name();

        Ok(LoginResponse {
            access_token,
            refresh_token,
            token_type: "Bearer".to_string(),
            expires_in: self.config.access_token_ttl.num_seconds(),
            user: UserInfo {
                id: user.id,
                email: user.email,
                first_name: user.first_name,
                last_name: user.last_name,
                full_name,
                status: user.status,
            },
        })
    }

    /// Rafraîchit un access token et fait tourner le refresh token.
    ///
    /// L'ancienne session est révoquée ; un nouveau refresh token est émis et
    /// retourné au client (rotation). Si le jeton présenté était déjà révoqué,
    /// toutes les sessions de l'utilisateur sont révoquées.
    pub async fn refresh(&self, req: &RefreshRequest) -> Result<RefreshResponse, AppError> {
        let claims = validate_refresh_token(&req.refresh_token, &self.config)?;

        let user = self
            .user_repo
            .find_by_id(claims.sub)
            .await?
            .ok_or_else(|| AppError::unauthorized("Utilisateur invalide"))?;
        if user.status != crate::modules::identity::dto::UserStatus::Active {
            return Err(AppError::unauthorized("Compte inactif"));
        }

        let new_jti = Uuid::new_v4();
        let new_expires_at = Utc::now() + self.config.refresh_token_ttl;
        let outcome = self
            .session_repo
            .rotate(claims.jti, new_jti, user.id, new_expires_at)
            .await?;

        match outcome {
            RotateOutcome::Ok => {
                let access_token = generate_access_token(&user.id, &user.email, &self.config)?;
                let refresh_token =
                    generate_refresh_token_with_jti(&user.id, new_jti, &self.config)?;
                Ok(RefreshResponse {
                    access_token,
                    refresh_token,
                    token_type: "Bearer".to_string(),
                    expires_in: self.config.access_token_ttl.num_seconds(),
                })
            }
            RotateOutcome::Unknown | RotateOutcome::Reused => Err(AppError::unauthorized(
                "Refresh token inconnu ou révoqué. Veuillez vous reconnecter.",
            )),
        }
    }

    /// Déconnexion effective : révoque toutes les sessions de l'utilisateur.
    pub async fn logout(&self, user_id: Uuid) -> Result<(), AppError> {
        self.session_repo.revoke_all(user_id).await
    }

    /// Émet une paire (access token, refresh token) et enregistre la session.
    async fn issue_tokens(&self, user: &User) -> Result<(String, String), AppError> {
        let access_token = generate_access_token(&user.id, &user.email, &self.config)?;
        let jti = Uuid::new_v4();
        let refresh_token = generate_refresh_token_with_jti(&user.id, jti, &self.config)?;
        let expires_at = Utc::now() + self.config.refresh_token_ttl;
        self.session_repo.record(user.id, jti, expires_at).await?;
        Ok((access_token, refresh_token))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessClaims {
    pub sub: Uuid,
    pub email: String,
    pub iat: i64,
    pub exp: i64,
    pub iss: String,
    pub aud: String,
    /// Type de jeton, exigé pour distinguer access et refresh.
    pub typ: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshClaims {
    pub sub: Uuid,
    pub iat: i64,
    pub exp: i64,
    pub iss: String,
    pub aud: String,
    pub jti: Uuid,
    /// Type de jeton, exigé pour distinguer access et refresh.
    pub typ: String,
}

fn jwt_secret() -> Result<String, AppError> {
    let secret = std::env::var("REFONTIQ_JWT_SECRET")
        .map_err(|_| AppError::internal("REFONTIQ_JWT_SECRET doit être configuré"))?;
    if secret.len() < SECRET_MIN_LEN {
        return Err(AppError::internal(
            "REFONTIQ_JWT_SECRET doit contenir au moins 32 caractères",
        ));
    }
    Ok(secret)
}

fn validation(config: &AuthConfig) -> Validation {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_issuer(&[config.issuer.as_str()]);
    validation.set_audience(&[config.audience.as_str()]);
    validation.validate_exp = true;
    validation.leeway = 0;
    validation
}

fn validate_token<T: DeserializeOwned>(token: &str, config: &AuthConfig) -> Result<T, AppError> {
    let secret = jwt_secret()?;
    decode::<T>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation(config),
    )
    .map(|data| data.claims)
    .map_err(|_| AppError::unauthorized("Token invalide ou expiré"))
}

pub fn generate_access_token(
    user_id: &Uuid,
    email: &str,
    config: &AuthConfig,
) -> Result<String, AppError> {
    let now = Utc::now();
    let claims = AccessClaims {
        sub: *user_id,
        email: email.to_string(),
        iat: now.timestamp(),
        exp: (now + config.access_token_ttl).timestamp(),
        iss: config.issuer.clone(),
        aud: config.audience.clone(),
        typ: "access".to_string(),
    };
    let secret = jwt_secret()?;
    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::internal(format!("Génération du jeton impossible: {e}")))
}

fn generate_refresh_token_with_jti(
    user_id: &Uuid,
    jti: Uuid,
    config: &AuthConfig,
) -> Result<String, AppError> {
    let now = Utc::now();
    let claims = RefreshClaims {
        sub: *user_id,
        iat: now.timestamp(),
        exp: (now + config.refresh_token_ttl).timestamp(),
        iss: config.issuer.clone(),
        aud: config.audience.clone(),
        jti,
        typ: "refresh".to_string(),
    };
    let secret = jwt_secret()?;
    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::internal(format!("Génération du jeton impossible: {e}")))
}

/// Valide un access token (signature, expiration, émetteur, audience, type).
pub fn validate_access_token(token: &str, config: &AuthConfig) -> Result<AccessClaims, AppError> {
    let claims = validate_token::<AccessClaims>(token, config)?;
    if claims.typ != "access" {
        return Err(AppError::unauthorized(
            "Mauvais type de jeton (access attendu)",
        ));
    }
    Ok(claims)
}

/// Valide un refresh token (signature, expiration, émetteur, audience, type).
fn validate_refresh_token(token: &str, config: &AuthConfig) -> Result<RefreshClaims, AppError> {
    let claims = validate_token::<RefreshClaims>(token, config)?;
    if claims.typ != "refresh" {
        return Err(AppError::unauthorized(
            "Mauvais type de jeton (refresh attendu)",
        ));
    }
    Ok(claims)
}

/// Vérifie un mot de passe en clair contre le hash (BCrypt).
pub fn verify_password(password: &str, hash: &str) -> bool {
    bcrypt::verify(password, hash).unwrap_or(false)
}
