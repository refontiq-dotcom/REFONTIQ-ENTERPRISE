//! Gestion d'entreprise et de services.

pub mod company;

pub use company::{
    Company, CompanyRepository, Department, DepartmentRepository, Employee, EmployeeRepository,
    Team, TeamRepository,
};
