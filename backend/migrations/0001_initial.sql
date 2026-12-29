-- Migration initiale (PHASE 1) : squelette minimal de vérification des fondations.
-- Le modèle de données complet sera défini en PHASE 2 (conception technique détaillée).

CREATE TABLE schema_migrations (
    version BIGINT PRIMARY KEY,
    name TEXT,
    applied_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE install_metadata (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    version TEXT NOT NULL DEFAULT '0.1.0'
);

INSERT INTO install_metadata (version) VALUES ('0.1.0');
