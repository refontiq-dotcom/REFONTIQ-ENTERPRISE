//! Gestion d'entreprise et de services.

#[allow(dead_code)] // Méthodes utilisées dans les phases de gestion organisationnelle futures
pub mod company;

pub use company::{CompanyRepository, DepartmentRepository, EmployeeRepository, TeamRepository};
