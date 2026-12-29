# REFONTIQ Enterprise Management Platform

Plateforme intégrée de gestion d'entreprise, modulaire, personnalisable et multi-sectorielle.

- **Éditeur / porteur du projet :** REFONTIQ
- **Backend :** Rust (monolithe modulaire — Tokio, Axum, SQLx, PostgreSQL)
- **Frontend :** TypeScript / React
- **Base de données :** PostgreSQL (une installation indépendante par entreprise cliente)
- **Langues :** français et anglais (v1)
- **Modèle :** licence par entreprise ; déploiement indépendant par client

## Document de référence

Le cahier des charges v2.0 est la spécification de référence du projet :
[`docs/SPECIFICATION-v2.0.md`](docs/SPECIFICATION-v2.0.md).

## État du projet (PHASE 0 — 29 décembre 2026)

La PHASE 0 (prise de connaissance et audit) est terminée :

- **Audit de l'environnement :** [`docs/AUDIT-PHASE-0.md`](docs/AUDIT-PHASE-0.md)
- **Livrables de la phase 0 :** rapport d'audit, inventaire des outils, liste des composants
  manquants (Rust, Docker), plan d'installation, risques identifiés.

## Prochaines étapes (PHASE 1 — préparation de l'environnement)

1. Installation de **rustup / Rust stable** et **Docker Desktop** (sous autorisation).
2. Initialisation du dépôt Git, `README.md`, `.gitignore`, `.env.example` et
   documentation de préparation.
3. Backend minimal compilable avec route de santé.
4. Base de test PostgreSQL (rôle dédié), migration initiale.
5. Frontend minimal, connexion frontend → backend.
6. Dockerfile + docker-compose, tests de base.

Ne commencer le développement fonctionnel qu'après validation des fondations
(partie 5.6 du cahier des charges).

## Organisation du dossier

```text
REFONTIQ-ENTERPRISE/
├── backend/        # backend Rust (à initialiser en PHASE 1)
├── frontend/       # frontend TypeScript/React (à initialiser en PHASE 1)
├── docs/           # documentation du projet
├── infrastructure/ # Docker, scripts, déploiement
├── README.md
└── .gitignore      # (PHASE 1)
```

La structure exacte sera justifiée et éventuellement ajustée après la PHASE 2
(conception technique détaillée), conformément à la partie 20 du cahier des charges.
