# REFONTIQ Enterprise Management Platform

Plateforme intégrée de gestion d'entreprise, modulaire, personnalisable et multi-sectorielle, développée et commercialisée par **REFONTIQ**.

Le produit est conçu pour être installé dans un environnement indépendant pour chaque entreprise cliente : données, utilisateurs, paramètres, fichiers et modules propres à chaque installation.

## Fiche projet

| Élément | Orientation |
|---|---|
| Éditeur | REFONTIQ |
| Backend cible | Rust — Tokio, Axum, SQLx |
| Frontend cible | React + TypeScript |
| Base de données | PostgreSQL |
| Architecture cible | Monolithe modulaire |
| Déploiement | Installation indépendante par entreprise cliente |
| Langues prévues | Français et anglais pour la v1 |
| Modèle commercial | Licence par entreprise, avec maintenance et support selon contrat |

Ces éléments décrivent l'orientation du projet. Ils ne signifient pas que tous les composants ou modules sont déjà implémentés.

## Documentation de référence

- **[Spécification fonctionnelle et technique v2.0](docs/SPECIFICATION-v2.0.md)** — périmètre cible, modules, architecture, sécurité, phases et critères d'acceptation.
- **[Rapport d'audit initial — PHASE 0](docs/AUDIT-PHASE-0.md)** — inventaire de l'environnement et constats consignés lors de l'audit.
- **[Revue de clôture — PHASE 0](docs/PHASE-0-REVIEW.md)** — clarification du statut de la phase 0, cohérence documentaire et points de contrôle restants.
- **[Préparation de l'environnement](docs/ENVIRONMENT_SETUP.md)** — versions et procédures déclarées par l'agent, avec l'état des vérifications.
- **[Référence visuelle](Design%20et%20interfaces.jpg)** — image à respecter lors de la conception des interfaces.

## État réel du projet

<details>
<summary>Résumé de l'avancement au 29 décembre 2026</summary>

### PHASE 0 — Audit et préparation documentaire

**Clôturée.** Le cahier des charges a été identifié, l'environnement a été inventorié, les composants manquants et les risques ont été recensés et un plan de préparation a été documenté.

### PHASE 1 — Préparation des fondations techniques

**En cours — non validée dans son ensemble.**

Le guide d'environnement indique que plusieurs préparatifs ont été réalisés sur le poste de développement :

- Rust/rustup et une toolchain GNU ont été installés ;
- une instance PostgreSQL locale de test distincte a été préparée ;
- le socle frontend Vite, React et TypeScript a été initialisé ;
- des résultats de build, de typecheck et de test frontend sont consignés dans le guide.

Ces résultats sont des constats rapportés par l'agent. Ils doivent être rejoués depuis un clone propre du dépôt pour confirmer la reproductibilité.

**Blocage prioritaire : publication du backend Rust.** Le backend a été observé comme une référence gitlink/sous-module non récupérable correctement depuis le dépôt parent. Les fichiers du backend ne sont pas accessibles aux chemins attendus dans le dépôt principal. Tant que ce point n'est pas corrigé, un clone standard ne permet pas de vérifier les fondations backend.

Autres validations encore nécessaires :

- build et tests backend depuis les sources récupérées par Git ;
- connexion réelle backend → PostgreSQL de test ;
- appel réel frontend → API ;
- validation Docker/Compose, actuellement en attente d'installation de Docker Desktop.

### Modules métier

Les modules RH, Finance, CRM, Stocks, Achats, Projets et les extensions sectorielles appartiennent au périmètre cible, mais ne doivent pas être considérés comme développés ou livrés à ce stade.

</details>

## Priorités immédiates

1. Corriger la publication du backend Rust dans le dépôt principal, ou configurer un sous-module valide et accessible.
2. Vérifier qu'un clone propre récupère toutes les sources et migrations.
3. Rejouer les tests backend et frontend, le build et le typecheck.
4. Vérifier les communications frontend/API et backend/PostgreSQL.
5. Mettre à jour les rapports à partir des résultats effectivement obtenus.
6. Passer ensuite à la PHASE 2 : architecture détaillée, modèle de données, domaines métier, permissions et contrats API.

## Structure du dépôt

La structure réelle doit être vérifiée dans GitHub et dans un clone propre. La structure cible et ses justifications sont définies dans la spécification v2.0, partie 20. Ne pas considérer un chemin indiqué dans la documentation comme une preuve que ses fichiers sont effectivement versionnés et récupérables.

## Règles de contribution et de validation

- Auditer l'existant avant toute modification.
- Préserver le code et les données existants.
- Ne jamais déclarer une étape terminée sur la seule base d'une intention ou d'une commande non exécutée.
- Associer les validations aux commandes exécutées, versions utilisées et résultats observés.
- Ne pas intégrer de secrets dans Git ; utiliser les fichiers d'environnement locaux ignorés par Git.
- Les suppressions irréversibles, migrations destructives, changements de production, déploiements, dépenses et actions ayant un impact sur un client nécessitent une autorisation explicite.
- Respecter l'image de référence officielle pour les interfaces ; ne pas figer le design final avant son analyse.

## Statut

**Le projet est au début de sa réalisation.** La phase d'audit est clôturée, les fondations techniques sont en cours de préparation et aucun module métier ne doit être présenté comme achevé tant qu'il n'a pas été implémenté, testé et documenté.
