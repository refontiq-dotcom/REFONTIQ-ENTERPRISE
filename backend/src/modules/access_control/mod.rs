//! Access Control module — RBAC permissions

#[allow(dead_code)] // Méthodes utilisées dans les phases de gestion des permissions/rôles futures
pub mod permission;
#[allow(dead_code)] // Méthodes utilisées dans les phases de gestion des permissions/rôles futures
pub mod role;
#[allow(dead_code)] // Méthodes utilisées dans les phases de gestion des permissions/rôles futures
pub mod role_permission;

pub use permission::PermissionRepository;
pub use role::RoleRepository;
pub use role_permission::UserRoleRepository;
