# REFONTIQ Enterprise — backend (PHASE 1)

Backend Rust minimal : serveur Axum avec route de santé `GET /api/v1/health`,
migrations SQLx (`migrations/0001_initial.sql`) et tests unitaires intégrés.

## Chaîne de compilation (toolchain GNU)

**Choix : compilation avec `stable-x86_64-pc-windows-gnu` (MinGW) plutôt que MSVC.**

- La toolchain par défaut `stable-x86_64-pc-windows-msvc` (installée par rustup,
  niveau utilisateur : `%USERPROFILE%\.cargo\bin`) ne peut pas compiler sur ce
  poste : le linker MSVC (`link.exe`) est absent, aucun compilateur C/C++
  n'est installé, et l'installation de Visual Studio Build Tools échoue
  (exit 1602, droits administrateur requis).
- La toolchain GNU a donc été installée en niveau utilisateur (réversible) :
  `rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal`.

**Bouture technique** : le kit binutils auto-contenu de la toolchain GNU
(`.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained`)
fournit `dlltool.exe` mais **pas** l'assembleur `as.exe`. Sans `as.exe`,
`dlltool` échoue (`CreateProcess`) lors de la génération des bibliothèques
d'import Windows (`windows-sys`, `schannel`, …). La solution retenue :
installer **MinGW-w64 (mstorsjo) via Scoop** (niveau utilisateur, réversible
avec `scoop uninstall mingw`), ce qui fournit `as.exe` (et un `dlltool.exe`
complet). Le dossier `C:\Users\dukou\scoop\apps\mingw\current\bin` doit donc
figurer dans le `PATH` au moment du build.

> **Point de vigilance** : si des droits administrateur deviennent
> disponibles, la chaîne standard recommandée redevient
> **Visual Studio Build Tools** (composants C++ x64/x86, `link.exe` MSVC)
> avec la toolchain `stable-x86_64-pc-windows-msvc` de rustup ; la chainette
> GNU/MinGW n'est qu'un contournement de développement.

## Prérequis

- rustup (niveau utilisateur) : `%USERPROFILE%\.cargo\bin` dans le `PATH`.
- Toolchain GNU : `stable-x86_64-pc-windows-gnu` (installée par la
  commande ci-dessous si absente).
- MinGW-w64 (Scoop) : `C:\Users\dukou\scoop\apps\mingw\current\bin` dans le `PATH`.
- PostgreSQL 17 de test dédié sur `127.0.0.1:5434` (jamais les services
  système). Bases : `refontiq_enterprise` (dev) et `refontiq_enterprise_test`
  (tests). Démarrage si l'instance est arrêtée :

```powershell
.\setup-postgres.ps1
```

Le script utilise uniquement la grappe dédiée du projet, liée à la boucle
locale, et ne modifie ni n'arrête les services PostgreSQL système. Il crée
le rôle et la base s'ils sont absents, applique les migrations SQLx puis lance
les tests Rust. Exécuter PowerShell sans élévation.

## Commandes (PowerShell)

```powershell
# 1. Préparer le PATH (à refaire à chaque session)
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\scoop\apps\mingw\current\bin;$env:Path"

# 2. Installer la toolchain GNU si absente (niveau utilisateur, réversible)
rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal

# 3. Compiler
Set-Location G:\Projets\REFONTIQ-ENTERPRISE\backend
cargo +stable-x86_64-pc-windows-gnu build

# 4. Tester (tests unitaires : masquage d'URL, payload de santé)
cargo +stable-x86_64-pc-windows-gnu test

# 5. Démarrer le serveur (port dédié, base de test par défaut)
$env:BIND_ADDR = "127.0.0.1:8080"
cargo +stable-x86_64-pc-windows-gnu run
# ou directement : .\target\debug\refontiq-enterprise.exe

# 6. Vérifier la route de santé
curl http://127.0.0.1:8080/api/v1/health
# -> {"database":"ok","service":"refontiq-enterprise","status":"ok","version":"0.1.0"}
```

## Configuration

- `DATABASE_URL` : par défaut
  `postgres://refontiq@127.0.0.1:5434/refontiq_enterprise_test`.
- `BIND_ADDR` : par défaut `127.0.0.1:8080`.
- `RUST_LOG` : filtre journaux (par défaut `info`).

## Arrêt propre de l'instance de test (après validation)

```powershell
& 'C:\Program Files\PostgreSQL\17\bin\pg_ctl.exe' -D "G:\Projets\REFONTIQ-ENTERPRISE\infrastructure\pg-test\data" -w stop
```

Ne concerne que l'instance de test 5434 ; aucun service système n'est touché.
