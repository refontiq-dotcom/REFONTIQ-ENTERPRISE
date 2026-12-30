# Revue de sécurité et synchronisation — 30 décembre 2026

## Portée

Revue statique du dépôt GitHub à partir du commit `07aac5e`. Les modifications de cette branche sont proposées pour revue et ne sont pas encore fusionnées dans `main`. Aucun test Rust, TypeScript ou PostgreSQL n'a été exécuté dans un environnement local par cette revue distante.

## Corrections incluses dans cette branche

1. Remplacement de la signature JWT artisanale (XOR/DefaultHasher) par la bibliothèque `jsonwebtoken` utilisant HS256.
2. Vérification cryptographique des signatures, de l'expiration, de l'émetteur et de l'audience pour les access tokens et refresh tokens.
3. Suppression du secret JWT de développement codé en dur : `REFONTIQ_JWT_SECRET` est obligatoire et doit contenir au moins 32 octets.
4. Alignement du type TypeScript `LoginResponse` avec le champ `refresh_token` renvoyé par le backend.
5. Conservation du refresh token côté frontend, restauration de session via `/auth/refresh` au démarrage et suppression locale des jetons à la déconnexion.
6. Correction du chemin de cache npm dans GitHub Actions : `frontend/package-lock.json`.

## Points bloquants restant à traiter

### Révocation et cycle de vie des sessions
Le refresh token reste stateless. La méthode backend `logout` est un no-op et la route logout n'invalide aucun jeton côté serveur. Il faut concevoir une table de sessions/refresh tokens (hash du token ou identifiant `jti`, utilisateur, expiration, révocation, dates), une rotation des refresh tokens et une révocation effective. Ne pas présenter la déconnexion actuelle comme une révocation serveur.

### Autorisations RBAC
Le middleware d'authentification protège globalement les routes privées, mais le middleware `require_permission_middleware` n'est pas appliqué aux routes métier dans le routeur. Le composant frontend `ProtectedRoute.requiredPermission` ne réalise pas de contrôle effectif. Les permissions doivent être imposées côté backend, route par route ou via une couche de politique centralisée, avec tests d'accès autorisé/refusé. Le frontend ne doit être qu'un reflet de l'autorisation serveur.

### Configuration des secrets
Générer un secret distinct par installation cliente, aléatoire et non versionné. Vérifier que les fichiers `.env` sont ignorés par Git. Le secret d'exemple est un marqueur à remplacer, pas une valeur utilisable.

### Validation CI
Le dernier workflow connu échouait sur la configuration Node.js et sur `cargo fmt --check`. Le chemin npm a été corrigé dans cette branche. Le formatage Rust doit être exécuté localement avec `cargo fmt --all`, puis le résultat commité. La compilation, Clippy, les tests backend, le type-check, le build et les tests frontend doivent ensuite passer. La CI doit confirmer ces résultats après push.

### Dépendances Rust
L'ajout de `jsonwebtoken = "9"` nécessite une mise à jour de `backend/Cargo.lock` par Cargo dans l'environnement local (`cargo check` ou `cargo test`), puis de commiter le lockfile mis à jour.

## Séquence de reprise locale recommandée

1. Récupérer et intégrer cette branche après revue/merge.
2. Configurer localement `REFONTIQ_JWT_SECRET` avec une valeur aléatoire d'au moins 32 octets, sans la commiter.
3. Exécuter `cargo fmt --all`, `cargo check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`.
4. Exécuter `npm ci`, `npx tsc --noEmit`, `npm run build`, `npm test`.
5. Corriger les erreurs réelles avant de déclarer la validation terminée.
6. Traiter ensuite la persistance/révocation des sessions et l'application systématique du RBAC avant d'ajouter de nouveaux modules métier.

## Limites

Cette revue ne constitue pas une certification de sécurité. Les corrections JWT sont une amélioration majeure, mais le système ne doit pas être considéré comme prêt pour la production tant que les points bloquants ci-dessus et les tests d'intégration ne sont pas résolus.
