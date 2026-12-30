//! Service d'authentification et gestion des jetons.
use crate::errors::AppError;
use crate::modules::identity::dto::{RefreshRequest, RefreshResponse};
use crate::modules::identity::user::{User, UserRepository};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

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
    config: AuthConfig,
}
impl AuthService {
    pub fn new(pool: PgPool) -> Self {
        Self {
            user_repo: UserRepository::new(pool),
            config: AuthConfig::default(),
        }
    }

    pub async fn get_user_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        self.user_repo.find_by_email(email).await
    }

    pub async fn refresh(&self, req: &RefreshRequest) -> Result<RefreshResponse, AppError> {
        let claims: RefreshClaims = validate_token(&req.refresh_token, &self.config)?;
        let user = self
            .user_repo
            .find_by_id(claims.sub)
            .await?
            .ok_or_else(|| AppError::unauthorized("Utilisateur invalide"))?;
        if user.status != crate::modules::identity::dto::UserStatus::Active {
            return Err(AppError::unauthorized("Compte inactif"));
        }
        Ok(RefreshResponse {
            access_token: generate_access_token(&user.id, &user.email, &self.config)?,
            token_type: "Bearer".to_string(),
            expires_in: self.config.access_token_ttl.num_seconds(),
        })
    }

    // La révocation serveur nécessite un stockage persistant des sessions/tokens.
    // Cette méthode ne prétend donc pas révoquer un refresh token stateless.
    pub async fn logout(&self, _user_id: Uuid) -> Result<(), AppError> {
        Ok(())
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
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshClaims {
    pub sub: Uuid,
    pub iat: i64,
    pub exp: i64,
    pub iss: String,
    pub aud: String,
    pub jti: Uuid,
}

fn signing_key() -> Result<EncodingKey, AppError> {
    let secret = std::env::var("REFONTIQ_JWT_SECRET")
        .map_err(|_| AppError::internal("REFONTIQ_JWT_SECRET doit être configuré"))?;
    if secret.as_bytes().len() < 32 {
        return Err(AppError::internal(
            "REFONTIQ_JWT_SECRET doit contenir au moins 32 octets",
        ));
    }
    Ok(EncodingKey::from_secret(secret.as_bytes()))
}
fn decoding_key() -> Result<DecodingKey, AppError> {
    let secret = std::env::var("REFONTIQ_JWT_SECRET")
        .map_err(|_| AppError::internal("REFONTIQ_JWT_SECRET doit être configuré"))?;
    if secret.as_bytes().len() < 32 {
        return Err(AppError::internal(
            "REFONTIQ_JWT_SECRET doit contenir au moins 32 octets",
        ));
    }
    Ok(DecodingKey::from_secret(secret.as_bytes()))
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
    decode::<T>(token, &decoding_key()?, &validation(config))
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
    };
    encode(&Header::new(Algorithm::HS256), &claims, &signing_key()?)
        .map_err(|e| AppError::internal(format!("Génération du jeton impossible: {e}")))
}
pub fn generate_refresh_token(user_id: &Uuid, config: &AuthConfig) -> Result<String, AppError> {
    let now = Utc::now();
    let claims = RefreshClaims {
        sub: *user_id,
        iat: now.timestamp(),
        exp: (now + config.refresh_token_ttl).timestamp(),
        iss: config.issuer.clone(),
        aud: config.audience.clone(),
        jti: Uuid::new_v4(),
    };
    encode(&Header::new(Algorithm::HS256), &claims, &signing_key()?)
        .map_err(|e| AppError::internal(format!("Génération du jeton impossible: {e}")))
}
pub fn validate_access_token(token: &str, config: &AuthConfig) -> Result<AccessClaims, AppError> {
    validate_token(token, config)
}
fn validate_refresh_token(token: &str, config: &AuthConfig) -> Result<RefreshClaims, AppError> {
    validate_token(token, config)
}
pub fn verify_password(password: &str, hash: &str) -> bool {
    bcrypt::verify(password, hash).unwrap_or(false)
}
