//! DTOs pour l'API d'authentification et de gestion des utilisateurs.
//!
//! Ces structures sont sérialisées en JSON pour les réponses API.
//! Les structures d'entrée sont marquées avec #[derive(Deserialize)] et les sorties avec #[derive(Serialize)].

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ============================================================================
// DTOs d'authentification (flux de connexion/déconnexion)
// ============================================================================

/// Request : identifiants de connexion (email + mot de passe).
#[derive(Debug, Clone, Deserialize)]
pub struct LoginRequest {
    /// L'email de l'utilisateur (format valide vérifié par le serveur)
    pub email: String,
    /// Le mot de passe en clair (jamais stocké, toujours haché)
    pub password: String,
}

/// Response : données renvoyées après connexion réussie.
#[derive(Debug, Clone, Serialize)]
pub struct LoginResponse {
    /// Access token JWT (court cycle de vie, refreshable)
    #[serde(rename = "access_token")]
    pub access_token: String,
    /// Refresh token JWT (longue durée, permet de renouveler l'access token)
    #[serde(rename = "refresh_token")]
    pub refresh_token: String,
    /// Type de JWT (pour le client, "Bearer")
    pub token_type: String,
    /// Durée de vie en secondes
    pub expires_in: i64,
    /// Informations utilisateur
    pub user: UserInfo,
}

/// infos utilisateur dans les réponses authentifiées.
#[derive(Debug, Clone, Serialize)]
pub struct UserInfo {
    /// ID unique de l'utilisateur (UUID4)
    pub id: uuid::Uuid,
    /// Email (peut contenir des caractères non ASCII)
    pub email: String,
    /// Nom complet (optionnel, dérivé du prénom/nom)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    /// Prénom
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Nom de famille
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Statut de l'utilisateur
    pub status: UserStatus,
}

/// Statuts possibles d'un utilisateur.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UserStatus {
    /// Utilisateur actif, peut se connecter
    Active,
    /// Utilisateur désactivé (admin l'a bloqué)
    Inactive,
    /// Utilisateur en attente de validation (premier accès)
    Pending,
    /// Utilisateur suspendu (problème de paiement ou violation)
    Suspended,
}

// ============================================================================
// DTOs de gestion des utilisateurs (admin)
// ============================================================================

/// Request : création d'un nouvel utilisateur (par admin).
#[derive(Debug, Clone, Deserialize)]
pub struct CreateUserRequest {
    /// Email unique
    pub email: String,
    /// Mot de passe en clair (haché BCrypt avant stockage)
    pub password: String,
    /// Nom de famille
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Prénom
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// ID du service/équipe (optionnel)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_id: Option<uuid::Uuid>,
}

/// Request : mise à jour partielle d'un utilisateur.
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateUserRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_id: Option<uuid::Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<UserStatus>,
}

/// Response : utilisateur avec métadonnées.
#[derive(Debug, Clone, Serialize)]
pub struct UserResponse {
    pub id: uuid::Uuid,
    pub email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_id: Option<uuid::Uuid>,
    pub status: UserStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// ============================================================================
// DTOs de refresh de token
// ============================================================================

/// Request : échange du refresh token contre un nouveau access token.
#[derive(Debug, Clone, Deserialize)]
pub struct RefreshRequest {
    /// Le refresh token (JWT longue durée)
    pub refresh_token: String,
}

/// Response : nouveau access token.
#[derive(Debug, Clone, Serialize)]
pub struct RefreshResponse {
    #[serde(rename = "access_token")]
    pub access_token: String,
    pub token_type: String,
    pub expires_in: i64,
}

// ============================================================================
// DTOs de session (pour audit)
// ============================================================================

/// Informations de session actives.
#[derive(Debug, Clone, Serialize)]
pub struct SessionInfo {
    /// ID de session (UUID)
    pub session_id: uuid::Uuid,
    /// ID de l'utilisateur propriétaire
    pub user_id: uuid::Uuid,
    /// Horodatage de création
    pub created_at: DateTime<Utc>,
    /// Dernière activité
    pub last_activity: DateTime<Utc>,
    /// Adresse IP du client
    pub ip_address: String,
    /// User-Agent du navigateur/client
    pub user_agent: String,
}
