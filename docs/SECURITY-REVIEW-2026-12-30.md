# Revue de sécurité et synchronisation — 30 décembre 2026

## Portée

Revue statique du dépôt GitHub à partir du commit `07aac5e`. Les modifications de cette branche sont proposées pour revue et ne sont pas encore fusionnées dans `main`. Les travaux de sécurité complémentaires ont été réalisés localement sur la branche `feat/session-revocation-rbac` (basée sur `fix/security-authentication-foundation`) et vérifiés (cargo fmt/check/clippy/test/build-release, tsc/build/test frontend).

## Corrections incluses dans cette branche

1. Remplacement de la signature JWT artisanale (XOR/DefaultHasher) par la bibliothèque `jsonwebtoken` utilisant HS256.
2. Vérification cryptographique des signatures, de l'expiration, de l'émetteur et de l'audience pour les access tokens et refresh tokens.
3. Suppression du secret JWT de développement codé en dur : `REFONTIQ_JWT_SECRET` est obligatoire et doit contenir au moins 32 octets.
4. Alignement du type TypeScript `LoginResponse` avec le champ `refresh_token` renvoyé par le backend.
5. Conservation du refresh token côté frontend, restauration de session via `/auth/refresh` au démarrage et suppression locale des jetons à la déconnexion.
6. Correction du chemin de cache npm dans GitHub Actions : `frontend/package-lock.json`.
7. **[NOUVEAU]** Claim JWT explicite `typ` (`"access"` / `"refresh"`) pour différencier les types de jetons.
8. **[NOUVEAU]** Persistance serveur des sessions de refresh tokens (`refresh_token_sessions`, migration `0005`).
9. **[NOUVEAU]** Rotation des refresh tokens avec détection de réutilisation → révocation de toutes les sessions de l'utilisateur.
10. **[NOUVEAU]** Déconnexion réelle côté serveur via `AuthService::logout(user_id)` → `revoke_all`.
11. **[NOUVEAU]** Application du RBAC route par route via `require_permission()` sur tous les handlers protégés.
12. **[NOUVEAU]** Mise à jour de `Cargo.lock` avec `jsonwebtoken 9.3.1`.
13. **[NOUVEAU]** Mise à jour du frontend `AuthContext` pour persister le refresh token roté lors des refreshs et de la restauration de session.

## Points bloquants restant à traiter

### Révocation et cycle de vie des sessions
~~Le refresh token reste stateless.~~ **RÉSOLU.** Table `refresh_token_sessions` avec jti, user_id, issued_at, expires_at, revoked_at, replaced_by. Rotation avec détection de réutilisation et révocation de toutes les sessions. Déconnexion réelle via revoke_all. Reste à faire : tests d'intégration end-to-end (login → refresh → logout).

### Autorisations RBAC
~~Le middleware `require_permission_middleware` n'est pas appliqué aux routes métier.~~ **RÉSOLU pour le backend.** `require_permission()` appelé dans chaque handler protégé (permissions, roles, user_roles, users, organizations, admin_stats). Reste : vérification que les utilisateurs non autorisés sont réellement bloqués (tests d'accès autorisé/refusé). Le frontend `ProtectedRoute.requiredPermission` reste un reflet ; le contrôle effectif est côté serveur.

### Configuration des secrets
Générer un secret distinct par installation cliente, aléatoire et non versionné. Vérifier que les fichiers `.env` sont ignorés par Git. Le secret d'exemple est un marqueur à remplacer, pas une valeur utilisable. **Statut local :** `backend/.env` créé avec secret aléatoire ≥32 octets, ignoré par Git. À configurer en production/CI via GitHub Secrets.

### Validation CI
~~Le dernier workflow échouait sur Node.js et cargo fmt.~~ **RÉSOLU localement.** `cargo fmt --all`, `cargo check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test` (3/3), `cargo build --release` passent. `npm ci`, `npx tsc --noEmit` (0 erreur), `npm run build` (~89 kB gzip), `npm test` (1/1) passent. La CI GitHub doit confirmer après push.

### Dépendances Rust
~~`Cargo.lock` doit être mis à jour.~~ **RÉSOLU.** `Cargo.lock` mis à jour avec `jsonwebtoken 9.3.1`, commité.

## Séquence de reprise locale recommandée

1. ✅ Récupérer et intégrer cette branche après revue/merge. (en cours de revue)
2. ✅ Configurer localement `REFONTIQ_JWT_SECRET` avec une valeur aléatoire d'au moins 32 octets, sans la commiter.
3. ✅ Exécuter `cargo fmt --all`, `cargo check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`.
4. ✅ Exécuter `npm ci`, `npx tsc --noEmit`, `npm run build`, `npm test`.
5. ✅ Corriger les erreurs réelles avant de déclarer la validation terminée.
6. ✅ Traiter la persistance/révocation des sessions et l'application systématique du RBAC.

## Points restants pour la production

- Tests d'intégration end-to-end PostgreSQL (login → refresh rotation → logout → réutilisation détectée).
- MFA pour les rôles admin (selon PERMISSIONS_MATRIX.md).
- Configuration des secrets JWT en CI/CD (GitHub Secrets).
- Revue de sécurité du stockage des jetons côté frontend (localStorage → évaluer httpOnly cookies pour la production).
- Code review de la PR #2 et de la branche `feat/session-revocation-rbac` avant fusion dans `main` (autorisation explicite requise).

## Limites

Cette revue ne constitue pas une certification de sécurité. Les corrections JWT sont une amélioration majeure, mais le système ne doit pas être considéré comme prêt pour la production tant que les points restants et les tests d'intégration ne sont pas résolus.
