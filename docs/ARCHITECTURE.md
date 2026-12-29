# ARCHITECTURE — REFONTIQ Enterprise

## 1. Architecture globale

| Composant | Technologie | Remarques |
|-----------|------------|-----------|
| **Backend** | Rust (GNU/MinGW toolchain) | Monolithe modulaire, Tokio + Axum + SQLx |
| **Base de données** | PostgreSQL 17 | Instance de test sur port 5433, production sur port 5432 |
| **Frontend** | TypeScript + React 19 + Vite | ESM-only, @vitejs/plugin-react, strict mode |
| **API** | REST versionnée `/api/v1/` | OpenAPI 3.0, JSON, pagination/filtrage/tri |
| **Build / Déploiement** | Sans Docker (recommandé pour dev) | Docker disponible en PHASE 10 (production) |
| **Chaines de compilation** | `stable-x86_64-pc-windows-gnu` | MinGW-w64 (mstorsjo via Scoop) |
| **Système de design** | À figer à réception de la référence visuelle (PHASE 4) | Composants neutres préparés en attendant |

### Diagramme d'architecture (Mermaid)

```mermaid
flowchart TD
    subgraph FE ["Frontend (React + Vite)"]
        direction TB
        A[Navigateur] -->|HTTPS| B[Vite Dev Server:5173]
        B -->|proxy| C[Backend: Axum:8080]
    end

    subgraph BE ["Backend (Rust + Axum + SQLx)"]
        direction TB
        C -->|SQLx| D[PostgreSQL:5433 (test) / 5432 (prod)]
        C -->|Tracing| E[Tracing/Journaux]
    end

    subgraph DB ["Base de données PostgreSQL"]
        direction TB
        D -->|Tables| F[company, organization, user, role, permission, session, audit_log]
    end

    style FE fill:#e3f2fd,stroke:#1976d2,stroke-width:2px
    style BE fill:#e8f5e9,stroke:#2e7d32,stroke-width:2px
    style DB fill:#fff3e0,stroke:#ef6c00,stroke-width:2px
```

### 2. Frontières entre modules

Le backend organise les domaines métier suivants (convention du cahier des charges) :

| Domaine | Description | Entrées sortantes |
|---------|-------------|-------------------|
| **Identity** | Authentification, utilisateurs, sessions, MFA | API `/api/v1/auth/*` |
| **AccessControl** | RBAC, rôles, permissions, organisationnel | API `/api/v1/rbac/*` |
| **Organization** | Hiérarchie société/groupe/établissement/direction/service/équipe | API `/api/v1/org/*` |
| **Dashboard** | Widgets indicateurs, graphiques, activités récentes | API `/api/v1/dashboard/*` |
| **Documents** | Téléversement, classification, métadonnées, versions | API `/api/v1/docs/*` |
| **Notifications** | Notifications appli/email/webhook, workflows traçables | API `/api/v1/notifs/*` |
| **Audit** | Journalisation immuable des opérations sensibles | API `/api/v1/audit/*` |
| **HumanResources** | Employés, contrats, présences, recrutement | API `/api/v1/hr/*` |
| **Finance** | Comptabilité OHADA, factures, trésorerie, états financiers | API `/api/v1/finance/*` |
| **CRM** | Prospects, clients, ventes, pipeline commercial | API `/api/v1/crm/*` |
| **Inventory** | Articles, stocks, entrepôts, mouvements de matière | API `/api/v1/inv/*` |
| **Procurement** | Fournisseurs, bons de commande, réceptions, paiements fournisseurs | API `/api/v1/procurement/*` |
| **Projects** | Projets, tâches, jalons, budgétisation | API `/api/v1/projects/*` |
| **ITSupport** | Tickets, incidents, parc informatique, SLA | API `/api/v1/it/*` |
| **Assets** | Équipements, immobilisations, états, affectations | API `/api/v1/assets/*` |
| **Communication** | Annonces internes, notes, diffusion par groupe | API `/api/v1/comm/*` |
| **SectorModules** | 9 extensions sectorielles (formations, flotte, chantiers, etc.) | API `/api/v1/sectors/*` |
| **Licensing** | Gestion des licences, contrats, renouvellements | API `/api/v1/licensing/*` |

### 3. Stratégie de versioning API

- Tous les endpoints publics sont versionnés sous la forme `/api/v1/`
- Le versioning est effectué au niveau du chemin (path versioning), pas via les headers Accept
- Les versions mineures (v1.x) ajoutent des fonctionnalités rétrocompatibles
- Les versions majeures (v2.0) peuvent introduire des ruptures documentées avec migration guide
- Les erreurs d'API suivent un format standardisé :
  ```json
  {
    "error": "string",
    "message": "string",
    "code": "string",
    "path": "string",
    "timestamp": "ISO-8601"
  }
  ```

### 4. Chaîne de compilation (Rust GNU/Mingw)

| Outil | Version | Notes |
|-------|---------|-------|
| `rustup` | stable 1.101.0 | Installation utilisateur |
| `rustc` | 1.101.0 | Toolchain `stable-x86_64-pc-windows-gnu` |
| `cargo` | 1.101.0 | Utilise `cargo +stable-x86_64-pc-windows-gnu` |
| `mingw` | via Scoop (mstorsjo) | Assembleur `as.exe` requis par `dlltool` |
| `link.exe` | non disponible (MSVC absent) | Développement sur toolchain GNU/MinGW |
| `cargo fmt` | inclus | Formatage du code |
| `cargo clippy` | inclus | Linting |

> **Note :** L'équipe a fait le choix de la toolchain GNU/MinGW car l'installation de Visual Studio Build Tools (MSVC) nécessite des droits administrateur non disponibles sur ce poste. La chaîne GNU est un contournement de développement valide et réversible (`rustup toolchain uninstall stable-x86_64-pc-windows-gnu` + `scoop uninstall mingw`).

### 5. Choix de la chaîne Node

| Outil | Version | Notes |
|-------|---------|-------|
| `node` | 26.13.1 | Version installée sur le poste |
| `npm` | 11.20.0 | Vient avec Node 26 |
| `yarn` | non installé | Non requis |
| `pnpm` | non installé | Non requis |
| `vite` | 5.3.0+ | Utilisé avec `@vitejs/plugin-react` |
| `@vitejs/plugin-react` | 5.2.0 | ESM-only, nécessite `"type": "module"` dans package.json |

> **Note :** Node 26 est une version très récente. La compatibilité avec les dépendances React 19 et Vite 5 a été validée. Aucun changement de version n'est requis pour la PHASE 2.

---

## 6. Prochaines étapes (PHASE 3)

- Initialisation de l'application backend (authentification, utilisateurs, rôles)
- Création du schéma de base de données initial
- Implémentation des API socle (`/api/v1/health`, `/api/v1/auth/login`, `/api/v1/auth/logout`)
- Scaffold du frontend (layout principal, connexion)
- Tests d'intégration minimale
