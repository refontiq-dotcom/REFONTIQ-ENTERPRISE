//! Access Control module — RBAC permissions

pub mod permission;
pub mod role;
pub mod role_permission;

pub use permission::{Permission, PermissionRepository};
pub use role::{Role, RoleRepository};
pub use role_permission::{UserRole, UserRoleRepository};
