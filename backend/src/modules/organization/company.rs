//! Gestion de l'entreprise, services et équipes.

use crate::errors::AppError;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, FromRow)]
pub struct Company {
    pub id: Uuid,
    pub name: String,
    pub domain: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, FromRow)]
pub struct Department {
    pub id: Uuid,
    pub company_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, FromRow)]
pub struct Team {
    pub id: Uuid,
    pub department_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, FromRow)]
pub struct Employee {
    pub id: Uuid,
    pub user_id: Uuid,
    pub team_id: Uuid,
    pub position: Option<String>,
    pub hire_date: chrono::DateTime<chrono::Utc>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// Repository pour les opérations sur les entreprises.
pub struct CompanyRepository {
    pool: PgPool,
}

impl CompanyRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Trouve une entreprise par son ID.
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Company>, AppError> {
        sqlx::query_as::<_, Company>(
            "SELECT id, name, domain, created_at, updated_at FROM companies WHERE id = $1 AND deleted_at IS NULL"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Trouve une entreprise par son nom.
    pub async fn find_by_name(&self, name: &str) -> Result<Option<Company>, AppError> {
        sqlx::query_as::<_, Company>(
            "SELECT id, name, domain, created_at, updated_at FROM companies WHERE name = $1 AND deleted_at IS NULL"
        )
        .bind(name)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Liste toutes les entreprises.
    pub async fn list(&self, limit: i64, offset: i64) -> Result<Vec<Company>, AppError> {
        sqlx::query_as::<_, Company>(
            "SELECT id, name, domain, created_at, updated_at FROM companies WHERE deleted_at IS NULL ORDER BY name LIMIT $1 OFFSET $2"
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Crée une nouvelle entreprise.
    pub async fn create(&self, name: &str, domain: Option<&str>) -> Result<Company, AppError> {
        sqlx::query_as::<_, Company>(
            "INSERT INTO companies (name, domain) VALUES ($1, $2) RETURNING id, name, domain, created_at, updated_at"
        )
        .bind(name)
        .bind(domain)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Met à jour une entreprise.
    pub async fn update(
        &self,
        id: Uuid,
        name: &str,
        domain: Option<&str>,
    ) -> Result<Company, AppError> {
        sqlx::query_as::<_, Company>(
            "UPDATE companies SET name = $1, domain = $2, updated_at = NOW() WHERE id = $3 AND deleted_at IS NULL RETURNING id, name, domain, created_at, updated_at"
        )
        .bind(name)
        .bind(domain)
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Supprime une entreprise (soft delete).
    pub async fn delete(&self, id: Uuid) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE companies SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(AppError::from)?;
        Ok(result.rows_affected() > 0)
    }
}

/// Repository pour les opérations sur les départements.
pub struct DepartmentRepository {
    pool: PgPool,
}

impl DepartmentRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Trouve un département par son ID.
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Department>, AppError> {
        sqlx::query_as::<_, Department>(
            "SELECT id, company_id, name, description, created_at, updated_at FROM departments WHERE id = $1 AND deleted_at IS NULL"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Liste les départements d'une entreprise.
    pub async fn list_by_company(
        &self,
        company_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Department>, AppError> {
        sqlx::query_as::<_, Department>(
            "SELECT id, company_id, name, description, created_at, updated_at FROM departments WHERE company_id = $1 AND deleted_at IS NULL ORDER BY name LIMIT $2 OFFSET $3"
        )
        .bind(company_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Crée un nouveau département.
    pub async fn create(
        &self,
        company_id: Uuid,
        name: &str,
        description: Option<&str>,
    ) -> Result<Department, AppError> {
        sqlx::query_as::<_, Department>(
            "INSERT INTO departments (company_id, name, description) VALUES ($1, $2, $3) RETURNING id, company_id, name, description, created_at, updated_at"
        )
        .bind(company_id)
        .bind(name)
        .bind(description)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Met à jour un département.
    pub async fn update(
        &self,
        id: Uuid,
        name: &str,
        description: Option<&str>,
    ) -> Result<Department, AppError> {
        sqlx::query_as::<_, Department>(
            "UPDATE departments SET name = $1, description = $2, updated_at = NOW() WHERE id = $3 AND deleted_at IS NULL RETURNING id, company_id, name, description, created_at, updated_at"
        )
        .bind(name)
        .bind(description)
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Supprime un département (soft delete).
    pub async fn delete(&self, id: Uuid) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE departments SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(AppError::from)?;
        Ok(result.rows_affected() > 0)
    }
}

/// Repository pour les opérations sur les équipes.
pub struct TeamRepository {
    pool: PgPool,
}

impl TeamRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Trouve une équipe par son ID.
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Team>, AppError> {
        sqlx::query_as::<_, Team>(
            "SELECT id, department_id, name, description, created_at, updated_at FROM teams WHERE id = $1 AND deleted_at IS NULL"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Liste les équipes d'un département.
    pub async fn list_by_department(
        &self,
        department_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Team>, AppError> {
        sqlx::query_as::<_, Team>(
            "SELECT id, department_id, name, description, created_at, updated_at FROM teams WHERE department_id = $1 AND deleted_at IS NULL ORDER BY name LIMIT $2 OFFSET $3"
        )
        .bind(department_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Crée une nouvelle équipe.
    pub async fn create(
        &self,
        department_id: Uuid,
        name: &str,
        description: Option<&str>,
    ) -> Result<Team, AppError> {
        sqlx::query_as::<_, Team>(
            "INSERT INTO teams (department_id, name, description) VALUES ($1, $2, $3) RETURNING id, department_id, name, description, created_at, updated_at"
        )
        .bind(department_id)
        .bind(name)
        .bind(description)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Met à jour une équipe.
    pub async fn update(
        &self,
        id: Uuid,
        name: &str,
        description: Option<&str>,
    ) -> Result<Team, AppError> {
        sqlx::query_as::<_, Team>(
            "UPDATE teams SET name = $1, description = $2, updated_at = NOW() WHERE id = $3 AND deleted_at IS NULL RETURNING id, department_id, name, description, created_at, updated_at"
        )
        .bind(name)
        .bind(description)
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Supprime une équipe (soft delete).
    pub async fn delete(&self, id: Uuid) -> Result<bool, AppError> {
        let result =
            sqlx::query("UPDATE teams SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL")
                .bind(id)
                .execute(&self.pool)
                .await
                .map_err(AppError::from)?;
        Ok(result.rows_affected() > 0)
    }
}

/// Repository pour les opérations sur les employés.
pub struct EmployeeRepository {
    pool: PgPool,
}

impl EmployeeRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Trouve un employé par son ID.
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Employee>, AppError> {
        sqlx::query_as::<_, Employee>(
            "SELECT id, user_id, team_id, position, hire_date, created_at, updated_at FROM employees WHERE id = $1 AND deleted_at IS NULL"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Trouve un employé par son user_id.
    pub async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<Employee>, AppError> {
        sqlx::query_as::<_, Employee>(
            "SELECT id, user_id, team_id, position, hire_date, created_at, updated_at FROM employees WHERE user_id = $1 AND deleted_at IS NULL"
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Liste les employés d'une équipe.
    pub async fn list_by_team(
        &self,
        team_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Employee>, AppError> {
        sqlx::query_as::<_, Employee>(
            "SELECT id, user_id, team_id, position, hire_date, created_at, updated_at FROM employees WHERE team_id = $1 AND deleted_at IS NULL ORDER BY hire_date LIMIT $2 OFFSET $3"
        )
        .bind(team_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Crée un nouvel employé.
    pub async fn create(
        &self,
        user_id: Uuid,
        team_id: Uuid,
        position: Option<&str>,
        hire_date: chrono::DateTime<chrono::Utc>,
    ) -> Result<Employee, AppError> {
        sqlx::query_as::<_, Employee>(
            "INSERT INTO employees (user_id, team_id, position, hire_date) VALUES ($1, $2, $3, $4) RETURNING id, user_id, team_id, position, hire_date, created_at, updated_at"
        )
        .bind(user_id)
        .bind(team_id)
        .bind(position)
        .bind(hire_date)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Met à jour un employé.
    pub async fn update(
        &self,
        id: Uuid,
        position: Option<&str>,
        team_id: Option<Uuid>,
    ) -> Result<Employee, AppError> {
        sqlx::query_as::<_, Employee>(
            "UPDATE employees SET position = COALESCE($1, position), team_id = COALESCE($2, team_id), updated_at = NOW() WHERE id = $3 AND deleted_at IS NULL RETURNING id, user_id, team_id, position, hire_date, created_at, updated_at"
        )
        .bind(position)
        .bind(team_id)
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    /// Supprime un employé (soft delete).
    pub async fn delete(&self, id: Uuid) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE employees SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(AppError::from)?;
        Ok(result.rows_affected() > 0)
    }
}
