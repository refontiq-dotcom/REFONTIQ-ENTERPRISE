# DATABASE_SCHEMA.md (draft) — REFONTIQ Enterprise

## Schéma PostgreSQL initial — tables principales

Toutes les tables utilisent **snake_case** pour les noms de colonnes et contraintes.
Les entités métier utilisent **UUID**, tandis que les identifiants de suivi utilisent **BIGSERIAL**.

### 1. Table `company` — Entreprise cliente

```sql
CREATE TABLE company (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    logo_url TEXT,
    timezone VARCHAR(50) NOT NULL DEFAULT 'UTC',
    currency_main VARCHAR(10) NOT NULL DEFAULT 'EUR',
    currency_secondary JSONB,
    language VARCHAR(10) NOT NULL DEFAULT 'fr',
    status VARCHAR(20) NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

### 2. Table `organization` — Hiérarchie organisationnelle

```sql
CREATE TABLE organization (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    company_id UUID NOT NULL REFERENCES company(id) ON DELETE CASCADE,
    parent_id UUID REFERENCES organization(id) ON DELETE SET NULL,
    level VARCHAR(20) NOT NULL,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    status VARCHAR(20) NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_organization_name_parent UNIQUE (name, parent_id)
);
```

### 3. Table `users` — Utilisateurs du système

```sql
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    company_id UUID NOT NULL REFERENCES company(id) ON DELETE CASCADE,
    organization_id UUID REFERENCES organization(id) ON DELETE SET NULL,
    email VARCHAR(255) NOT NULL UNIQUE,
    password_hash VARCHAR(255) NOT NULL,
    password_salt VARCHAR(255),
    status VARCHAR(20) NOT NULL DEFAULT 'active',
    role VARCHAR(30) NOT NULL DEFAULT 'employe',
    scope_org_id UUID REFERENCES organization(id),
    mfa_enabled BOOLEAN NOT NULL DEFAULT FALSE,
    failed_login_count INT NOT NULL DEFAULT 0,
    last_login_at TIMESTAMPTZ,
    last_failed_login_at TIMESTAMPTZ,
    password_expires_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

### 4. Table `roles` — Rôles RBAC

```sql
CREATE TABLE roles (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    company_id UUID NOT NULL REFERENCES company(id) ON DELETE CASCADE,
    name VARCHAR(50) NOT NULL,
    description TEXT,
    is_system BOOLEAN NOT NULL DEFAULT FALSE,
    status VARCHAR(20) NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_roles_name_company UNIQUE (name, company_id)
);
```

### 5. Table `permissions` — Permissions granulaires

```sql
CREATE TABLE permissions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    company_id UUID NOT NULL REFERENCES company(id) ON DELETE CASCADE,
    name VARCHAR(100) NOT NULL,
    description TEXT,
    resource VARCHAR(50) NOT NULL,
    action VARCHAR(20) NOT NULL,
    is_system BOOLEAN NOT NULL DEFAULT FALSE,
    status VARCHAR(20) NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_permissions_name_company UNIQUE (name, company_id)
);
```

### 6. Table `role_permission` — Grille d'association rôle/permission

```sql
CREATE TABLE role_permission (
    role_id UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    permission_id UUID NOT NULL REFERENCES permissions(id) ON DELETE CASCADE,
    granted_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (role_id, permission_id)
);
```

### 7. Table `sessions` — Sessions actives

```sql
CREATE TABLE sessions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token_hash VARCHAR(255) NOT NULL,
    refresh_token_hash VARCHAR(255),
    ip_inet INET,
    user_agent TEXT,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    revoked_at TIMESTAMPTZ,
    CONSTRAINT uq_sessions_token_hash UNIQUE (token_hash)
);

CREATE INDEX idx_sessions_user_id ON sessions(user_id);
CREATE INDEX idx_sessions_expires ON sessions(expires_at);
```

### 8. Table `audit_log` — Journal d'audit immuable

```sql
CREATE TABLE audit_log (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID REFERENCES users(id) ON DELETE SET NULL,
    action VARCHAR(100) NOT NULL,
    resource_type VARCHAR(50) NOT NULL,
    resource_id UUID,
    details JSONB,
    ip_inet INET,
    user_agent TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_audit_user ON audit_log(user_id);
CREATE INDEX idx_audit_created ON audit_log(created_at);
CREATE INDEX idx_audit_action ON audit_log(action);
```

## 9. Relations principales

| Table | Clé étrangère | Table référencée | Action |
|-------|--------------|------------------|--------|
| `organization` | `company_id` | `company` | CASCADE |
| `organization` | `parent_id` | `organization` | SET NULL |
| `users` | `company_id` | `company` | CASCADE |
| `users` | `organization_id` | `organization` | SET NULL |
| `roles` | `company_id` | `company` | CASCADE |
| `permissions` | `company_id` | `company` | CASCADE |
| `role_permission` | `role_id` | `roles` | CASCADE |
| `role_permission` | `permission_id` | `permissions` | CASCADE |
| `sessions` | `user_id` | `users` | CASCADE |
| `audit_log` | `user_id` | `users` | SET NULL |

## 10. Identifiants

- **UUID** (version 4 via `gen_random_uuid()`) pour toutes les entités métier
- **BIGSERIAL** pour les compteurs comptables si nécessaire (convention OHADA)

## 11. Index et optimisations

| Table | Index | But |
|-------|-------|-----|
| `users` | `idx_users_company_email` `(company_id, email)` | Recherche utilisateur par entreprise |
| `organization` | `idx_org_company_level` `(company_id, level)` | Parcours hiérarchique |
| `role_permission` | PRIMARY KEY | Intégrité de la grille |
| `sessions` | `idx_sessions_user_id`, `idx_sessions_expires` | Gestion sessions |
| `audit_log` | `idx_audit_user_created` | Requêtes de traçabilité |

