# PERMISSIONS_MATRIX.md (draft) — REFONTIQ Enterprise

## Matrice initiale des permissions RBAC

Cette matrice définit les permissions de base pour les 9 rôles socle initiaux. Les extensions sectorielles ajouteront des permissions au fur et à mesure des phases de développement (PHASE 6-7).

---

## 1. Rôles initiaux

| Rôle | Description | Héritage |
|------|-------------|----------|
| **admin_principal** | Administrateur principal, accès complet à toute l'installation | Aucun (racine) |
| **admin** | Administrateur avec accès illimité dans l'entreprise | `admin_principal` → gestion des admins |
| **direction** | Direction générale, accès aux indicateurs de performance | `admin` → accès aux rapports |
| **manager** | Responsable de département/service, gestion de son équipe | `direction` → accès ses données |
| **comptable** | Gestion comptable et financière | `manager` → accès écritures |
| **rh** | Gestion des ressources humaines | `manager` → accès dossiers employés |
| **employe** | Utilisateur standard, accès limité à ses données | `manager` → accès ses propres données |
| **auditeur** | Accès en lecture seule, audit et reporting | Accès en lecture à tout |
| **lecteur** | Accès en lecture seule, données visibles | Aucun |

---

## 2. Permissions par module

### Format de nommage

Les permissions suivent le format : `module:action` (ex: `finance:invoice:read`)

### Module d'Administration Générale (`company:*`)

| Permission | Description | admin_principal | admin | direction | manager | comptable | rh | employe | auditeur | lecteur |
|------------|-------------|-----------------|-------|-----------|---------|-----------|-----|---------|----------|---------|
| `company:read` | Lire les paramètres de l'entreprise | R | R | R | R | R | R | R | R | R |
| `company:update` | Modifier les paramètres | C | C | - | - | - | - | - | - | - |
| `company:module:activate` | Activer/désactiver un module | C | C | - | - | - | - | - | - | - |

### Module d'Identité (`user:*`)

| Permission | Description | admin_principal | admin | direction | manager | comptable | rh | employe | auditeur | lecteur |
|------------|-------------|-----------------|-------|-----------|---------|-----------|-----|---------|----------|---------|
| `user:create` | Créer un utilisateur | C | C | - | C | - | C | - | - | - |
| `user:read` | Lister les utilisateurs | R | R | R | R | R | R | R | R | R |
| `user:update` | Modifier les informations | C | C | - | C | - | C | M | - | - |
| `user:delete` | Supprimer un utilisateur | C | C | - | - | - | - | - | - | - |
| `user:reset_password` | Réinitialiser le mot de passe | C | C | - | - | - | - | - | - | - |
| `user:status` | Activer/suspendre un utilisateur | C | C | - | C | - | C | - | - | - |

### Module d'Accès (`role:*` et `permission:*`)

| Permission | Description | admin_principal | admin | direction | manager | comptable | rh | employe | auditeur | lecteur |
|------------|-------------|-----------------|-------|-----------|---------|-----------|-----|---------|----------|---------|
| `role:create` | Créer un rôle personnalisé | C | C | - | - | - | - | - | - | - |
| `role:read` | Lister les rôles | R | R | R | - | - | - | - | R | - |
| `role:delete` | Supprimer un rôle | C | C | - | - | - | - | - | - | - |
| `permission:assign` | Assigner des permissions | C | C | - | - | - | - | - | - | - |

### Module Organisationnel (`organization:*`)

| Permission | Description | admin_principal | admin | direction | manager | comptable | rh | employe | auditeur | lecteur |
|------------|-------------|-----------------|-------|-----------|---------|-----------|-----|---------|----------|---------|
| `organization:create` | Créer une entité | C | C | - | - | - | - | - | - | - |
| `organization:read` | Lister la hiérarchie | R | R | R | R | R | R | R | R | R |
| `organization:update` | Modifier les informations | C | C | - | C | - | - | - | - | - |
| `organization:delete` | Supprimer une entité | C | C | - | - | - | - | - | - | - |

### Module Documents (`document:*`)

| Permission | Description | admin_principal | admin | direction | manager | comptable | rh | employe | auditeur | lecteur |
|------------|-------------|-----------------|-------|-----------|---------|-----------|-----|---------|----------|---------|
| `document:upload` | Téléverser | C | C | C | C | C | C | C | - | - |
| `document:read` | Lire un document | R | R | R | R | R | R | R | R | R |
| `document:update` | Modifier les métadonnées | C | C | - | C | - | - | - | - | - |
| `document:delete` | Supprimer un document | C | C | - | C | - | - | - | - | - |
| `document:download` | Télécharger | R | R | R | R | R | R | R | R | R |

### Module Audit (`audit:*`)

| Permission | Description | admin_principal | admin | direction | manager | comptable | rh | employe | auditeur | lecteur |
|------------|-------------|-----------------|-------|-----------|---------|-----------|-----|---------|----------|---------|
| `audit:read` | Lire le journal | R | R | R | - | - | - | - | R | R |

---

## 3. Règles d'héritage organisationnel

1. **Montant en chaîne** : Un manager peut accéder aux données de sa hiérarchie inférieure
2. **Côté descente** : Un employé ne voit que ses propres données et celles de son sous-organisme
3. **Auditeur global** : Le rôle `auditeur` a accès en lecture à **toutes les données** de l'entreprise
4. **Restriction par module** : La désactivation d'un module masque automatiquement les permissions liées

---

## 4. Héritage des rôles (hiérarchie RBAC)

```text
admin_principal
        │
        ├─> admin (gestion admins)
        │         │
        │         ├─> direction (rapports)
        │         │         │
        │         │         ├─> manager
        │         │         │         ├─> comptable
        │         │         │         ├─> rh
        │         │         │         └─> employe
        │         │         │
        │         │         └─> auditeur ──> lecteur
        │
        └─> (permissions système)
```

---

## 5. Points de vigilance (à valider par professionnel)

| Point | Description | Statut |
|-------|-------------|--------|
| **Sécurité des écritures comptables** | Les écritures validées ne peuvent être modifiées que via annulation | À valider par expert SYSCOHADA |
| **Périodes clôturées** | Accès en lecture seule après clôture | À configurer selon règles OHADA |
| **MFA admin** | Requis pour rôles admin_principal et admin | À implémenter |
| **Protection des données RH** | Consentement, droit à l'oubli, archivage | À valider RGPD |

---

## 6. Extensions sectorielles (permission par module)

| Extension | Préfixe permissions | Exemples types |
|-----------|---------------------|----------------|
| **Formations** | `training:*` | `training:session:create`, `training:certificate:issue` |
| **Flotte** | `fleet:*` | `fleet:vehicle:assign`, `fleet:maintenance:create` |
| **Chantiers** | `project_construction:*` | `project_construction:milestone:update` |
| **Logistique** | `logistics:*` | `logistics:shipment:create` |
| **Scolaire** | `schooling:*` | `schooling:grade:enter`, `schooling:enrollment:register` |
| **Hôtellerie** | `hospitality:*` | `hospitality:stay:checkin` |
| **Médical** | `medical:*` | `medical:patient:view`, `medical:record:access` |
| **Sécurité** | `security:*` | `security:patrol:submit`, `security:guard:assign` |
| **Juridique** | `legal:*` | `legal:case:close`, `legal:document:view` |

