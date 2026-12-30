-- Migration 0003 : RBAC (roles, permissions, user_roles)

CREATE TABLE permissions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code VARCHAR(100) NOT NULL UNIQUE,
    description VARCHAR(255) NOT NULL,
    module VARCHAR(50) NOT NULL,
    action VARCHAR(50) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_permissions_code ON permissions(code);
CREATE INDEX idx_permissions_module ON permissions(module);

CREATE TABLE roles (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL UNIQUE,
    description VARCHAR(255),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE role_permissions (
    role_id UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    permission_id UUID NOT NULL REFERENCES permissions(id) ON DELETE CASCADE,
    PRIMARY KEY (role_id, permission_id)
);

CREATE TABLE user_roles (
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role_id UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    assigned_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, role_id)
);

CREATE INDEX idx_user_roles_user ON user_roles(user_id);
CREATE INDEX idx_user_roles_role ON user_roles(role_id);

-- Permissions de base
INSERT INTO permissions (code, description, module, action) VALUES
    ('user:read', 'Consulter les utilisateurs', 'user', 'read'),
    ('user:write', 'Creer/modifier les utilisateurs', 'user', 'write'),
    ('user:delete', 'Supprimer les utilisateurs', 'user', 'delete'),
    ('role:read', 'Consulter les rôles', 'role', 'read'),
    ('role:write', 'Creer/modifier les rôles', 'role', 'write'),
    ('organization:read', 'Consulter l''organisation', 'organization', 'read'),
    ('organization:write', 'Creer/modifier l''organisation', 'organization', 'write'),
    ('report:read', 'Consulter les rapports', 'report', 'read'),
    ('report:write', 'Creer/modifier les rapports', 'report', 'write');

-- Rôle administrateur avec toutes les permissions
INSERT INTO roles (name, description) VALUES ('admin', 'Administrateur system');

INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM roles r, permissions p WHERE r.name = 'admin';

-- Un admin par defaut (a creer manuellement ou via migration suivante)
