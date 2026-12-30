-- Migration 0005 : persistance et révocation des sessions de refresh tokens
-- (rotation à chaque /auth/refresh, déconnexion effective, détection de réutilisation)

CREATE TABLE refresh_token_sessions (
    jti UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    issued_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at TIMESTAMPTZ NOT NULL,
    revoked_at TIMESTAMPTZ,
    replaced_by UUID REFERENCES refresh_token_sessions(jti)
);

CREATE INDEX idx_refresh_token_sessions_user ON refresh_token_sessions(user_id);
CREATE INDEX idx_refresh_token_sessions_expires ON refresh_token_sessions(expires_at);
