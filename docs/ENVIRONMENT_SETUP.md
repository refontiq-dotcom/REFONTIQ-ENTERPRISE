# REFONTIQ Enterprise — Guide de préparation de l'environnement

## 1. Composants requis

| Composant    | Version    | État à la PHASE 0 | Résolution |
|--------------|-----------|--------------------|------------|
| Rust (rustc/cargo) | 1.101.0 stable | Absent | **Installé** (rustup, profil minimal, 2026-12-29) |
| PostgreSQL (serveur) | 17.12   | En service (5432) | Serveur existant conservé — non modifié |
| PostgreSQL (instance de test) | 17.12 | Crée (port 5433) | `infrastructure/pg-test` |
| Node.js | 26.13.1   | Présent | Non modifié |
| npm | 11.20.0   | Présent | Non modifié |
| Git | 2.56.1    | Présent | Non modifié |
| Docker Desktop | —     | **Absent** | **À installer (décision propriétaire)** |

## 2. Instance PostgreSQL de test

Instance locale dédiée au projet, indépendante du service 5432 :

```powershell
# Démarrage
& 'C:\Program Files\PostgreSQL\17\bin\pg_ctl.exe' -D "G:\Projets\REFONTIQ-ENTERPRISE\infrastructure\pg-test\data" -o "-p 5433 -c listen_addresses=127.0.0.1" -w start

# Vérification
& 'C:\Program Files\PostgreSQL\17\bin\psql.exe' -h 127.0.0.1 -p 5433 -U refontiq -d refontiq_enterprise_test -c 'select 1;'

# Arrêt
& 'C:\Program Files\PostgreSQL\17\bin\pg_ctl.exe' -D "G:\Projets\REFONTIQ-ENTERPRISE\infrastructure\pg-test\data" stop
```

- Utilisateur super-utilisateur local : `refontiq` (authentification `trust`, boucle locale uniquement).
- Bases : `refontiq_enterprise` (dev) et `refontiq_enterprise_test` (tests).
- Le rôle `refontiq` n'existe que dans cette instance locale de test ; il ne concerne
  aucun service en production ni le serveur 5432.

## 3. Rust (rustup)

- Installé au niveau utilisateur : `%USERPROFILE%\.cargo\bin` et `%USERPROFILE%\.rustup`.
- `%USERPROFILE%\.cargo\bin` est présent dans le PATH utilisateur.
- **État réel (vérifié le 2026-12-29)** :
  - Toolchain par défaut : `stable-x86_64-pc-windows-msvc` 1.101.0 (profil minimal).
    Elle est installée mais **ne peut pas compiler** sur ce poste : aucun
    linker MSVC (`link.exe`) ni compilateur C/C++ (cl/gcc/clang) n'est
    présent, et l'installation silencieuse de Visual Studio Build Tools a
    échoué (exit 1602, droits administrateur requis).
  - **Toolchain GNU installée pour la compilation** :
    `stable-x86_64-pc-windows-gnu` 1.101.0 (profil minimal), ajoutée par
    `rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal`.
    L'assembleur manquant du kit binutils auto-contenu de rustup (`as.exe`,
    requis par `dlltool`) est fourni par **MinGW-w64 (mstorsjo) installé via
    Scoop**, niveau utilisateur, réversible (`scoop uninstall mingw`).
  - Commandes de build effectives (voir `backend/README.md`) :
    - `cargo +stable-x86_64-pc-windows-gnu build`
    - `cargo +stable-x86_64-pc-windows-gnu test`
  - **Retour arrière** :
    - `rustup toolchain uninstall stable-x86_64-pc-windows-gnu` (toolchain GNU)
    - `scoop uninstall mingw` (assembleur MinGW)
    - ou en bloc : `rustup self uninstall` + suppression de `.rustup` et `.cargo`.
- **Note — Build Tools (point de vigilance)** : si des droits
  administrateur deviennent disponibles, la chaîne standard recommandée
  redevient **Visual Studio Build Tools** (composants C++ x64/x86, `link.exe`
  MSVC) avec la toolchain `stable-x86_64-pc-windows-msvc` de rustup ; la
  chaîne GNU/MinGW utilisée aujourd'hui est un contournement de
  développement. L'installation Build Tools échouant par manque de droits
  (exit 1602), elle n'a pas été relancée sans autorisation.

## 4. Commandes de base

```bash
# Backend
cd backend
cargo build          # compilation
cargo test           # tests unitaires
cargo run            # démarre le serveur (port 8080 par défaut, base de test 5433)

# Vérification de la route de santé
curl http://127.0.0.1:8080/api/v1/health
```

## 5. Docker (en attente de décision)

Docker Desktop n'est pas installé. Deux chemins possibles :

- **Avec Docker** : installation autorisée du propriétaire, puis `docker-compose up`
  (fichiers à créer en PHASE 1b) et validations 11-12 de la partie 5.6 du cahier des charges.
- **Sans Docker** (recommandé pour la suite du développement) : le backend compile et
  démarre nativement (Rust + PostgreSQL local + Node). La validation Docker reste
  documentée comme étape de PHASE 10 (production).

## 6. Vérifications réalisées (correspondance partie 5.6)

1. Rust et Cargo fonctionnent — **OK** (cargo 1.101.0, rustc 1.101.0).
2. Le backend minimal compile — à valider par `cargo build`.
3. Le serveur backend démarre — à valider par `cargo run`.
4. Une route de santé répond — `GET /api/v1/health` implémentée.
5. PostgreSQL démarre et accepte une connexion — **OK** (instance 5433, psql vérifié).
6. Le backend peut communiquer avec PostgreSQL — à valider par le test de route.
7. Une migration initiale peut être appliquée sur une base de test — `0001_initial.sql`
   prête ; validation par le démarrage du serveur.
8-9. Frontend — à préparer (PHASE 1b, choix du framework de build).
10. Variables d'environnement — `.env.example` prêt.
11-12. Docker — en attente de décision (voir §5).
13. Tests automatiques de base — `cargo test` (unitaires) ; à valider.
14. Git fonctionne — **OK** (git 2.56.1 ; dépôt à initialiser avec autorisation).
15. Fichiers sensibles exclus — `.gitignore` prêt.

## 7. Frontend (socle Vite + React + TypeScript — PHASE 1)

Dossier : `frontend`. Socle minimal ; le design définitif attend la référence
visuelle du propriétaire (PHASE 4). Aucun framework concurrent ni bibliothèque
UI n'est introduit.

### Versions finales figées (installées, 2026-12-29)

| Dépendance | Version installée |
|---|---|
| Node.js | 26.13.1 (non modifié) |
| react / react-dom | 19.3.1 |
| typescript | 5.9.3 |
| vite | 5.4.21 |
| @vitejs/plugin-react | 5.2.0 |
| vitest | 2.1.9 |
| @testing-library/react | 16.3.3 |
| @types/react, @types/react-dom | 19.x (19.3.x) |
| jsdom (env. de test vitest) | 31.3.0 (installé en 2026-12-29) |

Ajustements apportés :
- `"type": "module"` ajouté dans `frontend/package.json` (requis : `@vitejs/plugin-react`
  v5 est ESM-only ; sans ce flag, Vite 5 charge `vite.config.ts` en CJS et le build
  échoue).
- `jsdom` installé (dépendance de l'environnement de test de vitest, absente à l'origine).
- Script `test` : `vitest run` (exécution unique, non watch).
- Vitest n'est pas passé en v3 : il reste compatible avec `vite ^5.3.0` (figé),
  donc aucune mise à jour de Vite n'a été nécessaire.

### Commandes exactes (dans `frontend`)

```powershell
npm install            # déjà exécuté (node_modules présent) ; à relancer si package.json modifié
npm run dev            # serveur de développement, port 5173 (proxy /api -> http://127.0.0.1:8080)
npm run build          # build de production (sortie : frontend/dist)
npm run preview        # prévisualisation du build
npm test               # vitest (test de smoke du composant App)
```

Typecheck : `npx --no-install tsc --noEmit` (strict, `tsconfig.json`).

### État vérifié (2026-12-29)

- Build production : **OK** (33 modules transformés, `dist/` généré).
- Typecheck `tsc --noEmit` : **OK** (strict).
- Serveur de dev : **OK** — HTTP 200 sur le port 5173, HTML de base chargé,
  modules transformés. Note : sur ce poste Vite écoute sur l'adresse IPv6
  `localhost`/`::1` ; `curl http://127.0.0.1:5173` (IPv4) ne répond pas,
  utiliser `http://localhost:5173` (navigateurs concernés de même).
- Tests : **OK** — 1 test de smoke (`src/App.test.tsx`), `npm test` réussit.
- Fetch `/api/v1/health` : le backend (8080) n'étant pas forcément lancé,
  l'affichage « API injoignable » est le comportement attendu ; l'appel réel
  au backend reste à valider en PHASE 1b.