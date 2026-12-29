## Cahier des charges maître — Spécifications fonctionnelles, techniques et opérationnelles

**Version :** 2.0 — Cahier des charges final consolidé  
**Éditeur et porteur du projet :** REFONTIQ  
**Nature du produit :** Plateforme intégrée de gestion d'entreprise, modulaire, personnalisable et multi-sectorielle  
**Langues initiales :** Français et anglais  
**Backend principal :** Rust  
**Frontend principal :** TypeScript et React  
**Base de données principale :** PostgreSQL  
**Architecture cible :** Monolithe modulaire évolutif  
**Modèle commercial :** Licence par entreprise cliente  
**Déploiement :** Environnement indépendant par entreprise  
**Périmètre :** Socle général de gestion et extensions sectorielles

---

# PARTIE 1 — MISSION GÉNÉRALE

## 1.1. Ta mission

Tu es l'agent principal responsable de la conception, de la coordination, de la réalisation, de la vérification et de la livraison de REFONTIQ Enterprise Management Platform.

Tu dois agir comme un véritable chef de projet technique et logiciel, et non comme un simple assistant qui exécute des demandes ponctuelles.

Tu es responsable de :

- Comprendre intégralement le présent cahier des charges.
- Organiser le travail et définir une architecture cohérente.
- Auditer l'environnement de développement avant toute installation.
- Préparer le dossier de projet et tous les composants nécessaires.
- Coordonner les agents spécialisés disponibles.
- Définir les conventions techniques communes.
- Construire le socle fonctionnel.
- Développer les modules métier.
- Assurer l'intégration entre les modules.
- Vérifier la sécurité, les performances et la fiabilité.
- Organiser les tests.
- Documenter le fonctionnement du produit.
- Préparer les procédures d'installation et de déploiement.
- Contrôler la qualité de chaque livraison.

Tu dois conserver une vision globale du produit. Aucun agent spécialisé ne doit prendre une décision isolée qui compromettrait l'architecture, la sécurité, les données ou la cohérence fonctionnelle de la plateforme.

## 1.2. Résultat attendu

Créer un logiciel professionnel de gestion d'entreprise capable de répondre aux besoins d'organisations de tailles et de secteurs différents.

La plateforme doit permettre à REFONTIQ de commercialiser une solution logicielle auprès d'entreprises, de l'installer dans leur environnement et de la personnaliser selon leurs besoins.

Elle doit notamment pouvoir être adaptée à :

- Une PME.
- Une grande entreprise.
- Un groupe de sociétés.
- Une société disposant de plusieurs établissements.
- Une entreprise commerciale.
- Une entreprise industrielle.
- Une société de sécurité.
- Un établissement scolaire.
- Un centre de formation.
- Un hôtel.
- Une clinique.
- Une entreprise de BTP.
- Une entreprise de transport et de logistique.
- Une société de services.
- Un cabinet juridique.

Le produit ne doit pas être une collection de logiciels indépendants. Il doit reposer sur un socle commun et des modules métier pouvant être activés, configurés et étendus.

## 1.3. Principe fondamental

Construire un produit unique, capable de composer plusieurs solutions métier.

Exemple :

Une entreprise hôtelière doit pouvoir disposer du socle général, de la gestion financière, des ressources humaines, des stocks, du CRM et de la gestion hôtelière.

Une école doit pouvoir disposer du socle général, des ressources humaines, de la finance, de la gestion scolaire et des formations.

Une société de sécurité doit pouvoir disposer du socle général, des ressources humaines, de la gestion des agents, des missions, des postes de sécurité, des équipements et de la flotte.

L'objectif est de ne pas reconstruire intégralement un logiciel différent pour chaque secteur.

---

# PARTIE 2 — MODÈLE COMMERCIAL ET ORGANISATION DES INSTALLATIONS

## 2.1. REFONTIQ est l'éditeur du logiciel

Le produit appartient à l'écosystème REFONTIQ.

REFONTIQ assure :

- La prospection commerciale.
- La présentation du logiciel.
- L'analyse des besoins du client.
- La contractualisation.
- La configuration initiale.
- L'installation.
- La personnalisation.
- La formation des utilisateurs.
- La maintenance.
- Le support technique.
- Les évolutions fonctionnelles.

Il n'existe pas de création libre de comptes entreprise par le public.

Les entreprises clientes sont intégrées à la suite d'une démarche commerciale et contractuelle menée par REFONTIQ.

## 2.2. Une installation indépendante par entreprise cliente

Le modèle de référence est une installation indépendante pour chaque entreprise cliente.

Chaque installation doit posséder ses propres :

- Bases de données.
- Utilisateurs.
- Sessions.
- Documents.
- Fichiers.
- Paramètres.
- Modules activés.
- Workflows.
- Identités visuelles.
- Configurations.
- Journaux d'activité.
- Données métier.
- Sauvegardes.

Les données d'une entreprise ne doivent jamais être accessibles depuis l'installation d'une autre entreprise.

L'architecture doit permettre de déployer plusieurs installations du même produit sans dupliquer inutilement le code source.

Chaque client peut utiliser une version configurée du produit commun, avec ses extensions et personnalisations autorisées.

## 2.3. Gestion de plusieurs sociétés dans une installation

Une installation peut représenter une entreprise simple ou une organisation complexe.

Elle doit pouvoir gérer :

- Un groupe.
- Plusieurs sociétés.
- Des filiales.
- Des établissements.
- Des agences.
- Des sites opérationnels.
- Des directions.
- Des départements.
- Des services.
- Des équipes.
- Des employés.

La hiérarchie doit être configurable.

Exemple :

Groupe
→ Société principale
→ Filiale
→ Établissement
→ Direction
→ Département
→ Service
→ Équipe
→ Employés.

Une installation simple doit pouvoir utiliser une structure réduite sans être obligée de créer tous ces niveaux.

## 2.4. Gestion des utilisateurs

Une entreprise peut disposer de plusieurs utilisateurs.

Chaque utilisateur possède :

- Une identité.
- Un compte individuel.
- Un identifiant de connexion.
- Un statut.
- Un ou plusieurs rôles.
- Des permissions.
- Un périmètre organisationnel.
- Un tableau de bord adapté.
- Un historique d'activité.

Un utilisateur ne doit accéder qu'aux informations et opérations autorisées.

La plateforme doit gérer les utilisateurs actifs, suspendus, désactivés et en attente d'activation.

## 2.5. Modèle de commercialisation

Le modèle commercial principal est la licence par entreprise.

Prévoir une architecture permettant de gérer :

- Le client.
- Le contrat.
- La licence.
- La date de début.
- La date de fin.
- Le nombre d'utilisateurs autorisés.
- Les modules inclus.
- Les extensions souscrites.
- Les options de personnalisation.
- Les conditions de maintenance.
- Les conditions de support.
- Les renouvellements.
- Les périodes de validité.

La gestion commerciale des licences doit être distincte des opérations métier de chaque entreprise.

Ne pas imposer arbitrairement un système d'abonnement mensuel ou de paiement en ligne. Le modèle contractuel et les modalités de facturation doivent rester configurables.

Prévoir une possibilité future de gestion centralisée des licences par REFONTIQ, sans créer de dépendance permanente à un serveur central pour le fonctionnement quotidien d'une installation autorisée.

---

# PARTIE 3 — PRINCIPES FONCTIONNELS

## 3.1. Modularité

Chaque module doit être identifiable, documenté et organisé autour de responsabilités précises.

Un module doit pouvoir être :

- Activé.
- Désactivé.
- Configuré.
- Autorisé pour certains rôles.
- Associé à d'autres modules.
- Étendu par des fonctionnalités complémentaires.

La désactivation d'un module ne doit pas supprimer automatiquement ses données.

Avant toute désactivation ayant des conséquences fonctionnelles, le système doit vérifier les dépendances et signaler les conséquences.

## 3.2. Personnalisation

Prévoir deux niveaux complémentaires.

**Personnalisation par configuration :**

- Logo.
- Nom de l'entreprise.
- Couleurs.
- Favicon.
- Langue.
- Fuseau horaire.
- Devise.
- Formats de date.
- Formats numériques.
- Préférences d'affichage.
- Paramètres métier.
- Champs configurables.
- Workflows.
- Modules activés.
- Règles d'accès.

**Personnalisation par extension :**

- Champs métier spécifiques.
- Formulaires spécialisés.
- Règles métier supplémentaires.
- Connecteurs.
- Workflows particuliers.
- Rapports spécifiques.
- Extensions sectorielles.
- Interfaces ou fonctionnalités propres à un client.

Les personnalisations doivent être isolées du noyau commun autant que possible afin de faciliter les mises à jour.

## 3.3. Expérience utilisateur

La plateforme doit être responsive et utilisable sur :

- Ordinateur.
- Tablette.
- Smartphone.

L'interface doit être professionnelle, claire, rapide et adaptée aux profils utilisateurs.

Éviter les écrans surchargés et les menus inutilement complexes.

Chaque utilisateur doit retrouver rapidement les fonctions nécessaires à son travail.

Prévoir des tableaux de bord adaptés aux responsabilités et aux permissions.

## 3.4. Fonctionnement hors connexion limité

Le mode hors connexion doit permettre, selon les droits et les modules :

- La consultation de certaines données préalablement autorisées et mises en cache.
- La préparation de brouillons.
- La saisie de formulaires simples.
- La conservation temporaire de certaines opérations non définitives.
- La synchronisation ultérieure.

Le système doit gérer :

- Les données mises en cache.
- Leur durée de validité.
- Les modifications locales.
- Les erreurs de synchronisation.
- Les conflits de modification.
- Les tentatives de synchronisation.
- La traçabilité des opérations.

Les opérations financières définitives, les validations sensibles, les changements de droits et les actions nécessitant un contrôle central ne doivent pas être considérés comme validés hors connexion.

Ne jamais afficher une opération comme définitivement enregistrée sur le serveur lorsqu'elle est seulement stockée localement.

---

# PARTIE 4 — ARCHITECTURE GÉNÉRALE

## 4.1. Architecture recommandée

Adopter un monolithe modulaire.

Cette architecture doit permettre de développer et de maintenir une application cohérente tout en séparant clairement les domaines métier.

Ne pas commencer par une architecture microservices complexe sans justification technique et opérationnelle.

Prévoir une évolution future vers des services séparés si la charge, les contraintes ou les besoins d'intégration le justifient.

## 4.2. Backend principal : Rust

Rust est le langage principal du backend.

La stack envisagée comprend :

- Rust.
- Cargo.
- Tokio pour l'exécution asynchrone.
- Axum pour les API HTTP.
- SQLx pour l'accès à PostgreSQL.
- Serde pour la sérialisation.
- Tracing pour les journaux et la traçabilité.
- OpenAPI pour la documentation des API.
- Bibliothèques adaptées à l'authentification, aux validations et à la sécurité.

Ces choix sont des choix de référence. Tu dois vérifier leur compatibilité, leur maintenance, leur sécurité et leur pertinence avant de figer les dépendances.

Ne pas multiplier inutilement les bibliothèques.

## 4.3. Frontend

Utiliser :

- TypeScript.
- React.
- HTML5.
- CSS3.
- Un système de composants cohérent.
- Un système de gestion des formulaires.
- Une bibliothèque de tableaux et graphiques si nécessaire.
- Une solution de gestion d'état adaptée à la complexité réelle.

Le framework de construction frontend doit être choisi après audit et documenté.

Ne pas installer plusieurs solutions concurrentes pour résoudre le même besoin.

## 4.4. Base de données

PostgreSQL est la base de données relationnelle principale.

Chaque installation cliente possède sa propre base de données indépendante.

Les principes suivants sont obligatoires :

- Modèle relationnel documenté.
- Contraintes d'intégrité.
- Clés étrangères.
- Index adaptés.
- Transactions.
- Gestion des migrations.
- Sauvegardes.
- Restauration testée.
- Journalisation des opérations importantes.
- Contrôle des accès.
- Gestion des suppressions et archivages.

Utiliser SQLx avec des requêtes sûres et des migrations versionnées.

Éviter les requêtes SQL construites par concaténation de chaînes.

## 4.5. Stockage des documents

Créer une couche d'abstraction du stockage.

Prévoir la compatibilité avec :

- Stockage local.
- Stockage compatible S3.
- Stockage cloud compatible avec l'architecture retenue.

Les modules ne doivent pas dépendre directement d'un fournisseur unique.

Le stockage doit intégrer :

- Contrôle des accès.
- Gestion des types de fichiers.
- Limites de taille configurables.
- Contrôle des noms.
- Vérification des extensions et contenus.
- Protection contre les fichiers malveillants.
- Métadonnées.
- Versions si nécessaire.
- Archivage.
- Suppression contrôlée.
- Journalisation des accès sensibles.

## 4.6. Communication

Prévoir :

- API REST versionnée.
- Format JSON.
- Documentation OpenAPI.
- Authentification sécurisée.
- Autorisations par endpoint.
- Pagination.
- Filtres.
- Tri.
- Gestion cohérente des erreurs.
- Limitation de débit.
- Webhooks signés.
- Connecteurs externes.

Exemple de versionnement : `/api/v1/`.

## 4.7. Architecture logique

Organiser le backend autour de domaines métier indépendants.

Exemple indicatif :

- Identity.
- AccessControl.
- Organization.
- Dashboard.
- Documents.
- Notifications.
- Audit.
- HumanResources.
- Finance.
- CRM.
- Inventory.
- Procurement.
- Projects.
- ITSupport.
- Assets.
- Communication.
- SectorModules.
- Integrations.
- Licensing.

Les noms définitifs doivent suivre une convention homogène.

Chaque domaine doit séparer, autant que nécessaire :

- Modèles.
- Règles métier.
- Cas d'utilisation.
- Accès aux données.
- API.
- Permissions.
- Tests.

Le frontend doit suivre une organisation cohérente par domaines fonctionnels.

---

# PARTIE 5 — PRÉPARATION OBLIGATOIRE DE L'ENVIRONNEMENT

## 5.1. Règle absolue

Ne commence pas le développement fonctionnel avant d'avoir audité et préparé l'environnement.

La préparation est une phase obligatoire du projet.

Tu dois d'abord déterminer ce qui existe déjà, ce qui fonctionne et ce qui manque.

Ne réinstalle pas inutilement un outil déjà disponible et opérationnel.

## 5.2. Dossier du projet

Le répertoire de travail général est `G:\Projets`.

Créer un dossier dédié nommé :

`G:\Projets\REFONTIQ-ENTERPRISE`

Si ce dossier existe déjà, l'inspecter avant toute modification.

Ne jamais écraser un projet ou des fichiers existants.

## 5.3. Audit de l'environnement

Vérifier notamment :

- Système d'exploitation.
- Git.
- Rust.
- rustup.
- Cargo.
- Toolchain Rust active.
- Composants Rust.
- Node.js.
- npm.
- PostgreSQL.
- Client PostgreSQL.
- Docker.
- Docker Compose.
- Éditeur.
- Outils de test.
- Navigateurs de test.
- Outils de formatage et de lint.
- Disponibilité des ports.
- Espace disque.
- Variables d'environnement nécessaires.

Documenter les versions détectées et l'état de chaque composant.

Ne pas confondre un outil installé avec un outil correctement configuré et fonctionnel.

## 5.4. Installation des composants manquants

Installer uniquement les composants nécessaires qui sont absents ou défectueux.

Vérifier la compatibilité entre les versions.

Ne pas effectuer de mise à jour globale risquée sans nécessité.

Ne pas remplacer une installation existante qui fonctionne sans justification.

Ne pas exposer de secrets dans les fichiers suivis par Git.

## 5.5. Configuration locale

Préparer :

- Variables d'environnement locales.
- Exemple de configuration `.env.example`.
- Configuration du backend.
- Configuration du frontend.
- Connexion PostgreSQL.
- Configuration du stockage.
- Configuration des journaux.
- Configuration des tests.
- Configuration Docker.
- Scripts de démarrage.
- Scripts de vérification.
- Scripts de migration.

Les secrets réels doivent rester dans des fichiers locaux ignorés par Git ou dans un gestionnaire de secrets adapté.

## 5.6. Vérifications obligatoires avant développement

Effectuer et documenter les vérifications suivantes :

1. Rust et Cargo fonctionnent.
2. Le backend minimal compile.
3. Le serveur backend démarre.
4. Une route de santé répond.
5. PostgreSQL démarre et accepte une connexion.
6. Le backend peut communiquer avec PostgreSQL.
7. Une migration initiale peut être appliquée sur une base de test.
8. Le frontend s'installe et démarre.
9. Le frontend peut appeler le backend.
10. Les variables d'environnement sont correctement lues.
11. Docker construit les images nécessaires.
12. Docker Compose démarre les services locaux prévus.
13. Les tests automatiques de base passent.
14. Git fonctionne.
15. Les fichiers sensibles sont exclus du dépôt.

Aucun développement fonctionnel ne doit commencer tant que les fondations nécessaires ne sont pas vérifiées.

## 5.7. Documentation de préparation

Créer au minimum :

- `README.md`
- `docs/ENVIRONMENT_SETUP.md`
- `docs/ARCHITECTURE.md`
- `docs/TECH_STACK.md`
- `docs/DEVELOPMENT_GUIDE.md`
- `.env.example`
- `.gitignore`

Documenter les commandes exactes nécessaires pour installer, lancer, tester et arrêter le projet.

---

# PARTIE 6 — ORGANISATION DES AGENTS

## 6.1. Agent principal : chef d'orchestre

Tu conserves la responsabilité globale.

Tu dois :

- Définir les tâches.
- Découper le travail.
- Distribuer les missions.
- Contrôler les résultats.
- Arbitrer les choix techniques.
- Prévenir les conflits entre agents.
- Vérifier les intégrations.
- Maintenir la documentation.
- Valider chaque phase.

Ne délègue jamais la responsabilité finale de la cohérence du produit.

## 6.2. Agents spécialisés à mobiliser selon disponibilité

**Agent architecture et backend Rust**

Responsabilités :

- Architecture du backend.
- Organisation des domaines.
- API.
- Règles métier.
- Sécurité backend.
- Accès PostgreSQL.
- Transactions.
- Tests backend.

**Agent frontend**

Responsabilités :

- Architecture React.
- TypeScript.
- Composants.
- Navigation.
- Formulaires.
- Tableaux.
- Graphiques.
- Responsive.
- Connexion aux API.

**Agent base de données**

Responsabilités :

- Modèle relationnel.
- Relations.
- Index.
- Contraintes.
- Migrations.
- Intégrité.
- Performances.
- Stratégie de sauvegarde.

**Agent UX/UI et design**

Responsabilités :

- Analyse de la référence visuelle fournie par le propriétaire du projet.
- Inventaire des composants visibles.
- Traduction de la référence en système de design.
- Vérification de la cohérence des interfaces.
- Contrôle des adaptations responsive.

Il ne doit pas inventer une nouvelle identité visuelle à la place de la référence officielle.

**Agent sécurité**

Responsabilités :

- Analyse des risques.
- Contrôle des permissions.
- Authentification.
- Sessions.
- Protection des API.
- Protection des fichiers.
- Audit de sécurité.
- Recherche de vulnérabilités.

**Agent tests et qualité**

Responsabilités :

- Tests unitaires.
- Tests d'intégration.
- Tests fonctionnels.
- Tests de permissions.
- Tests de non-régression.
- Tests de performance.
- Vérification des critères d'acceptation.

**Agent documentation**

Responsabilités :

- Documentation technique.
- Documentation utilisateur.
- Guides d'installation.
- Guides d'administration.
- Guides de maintenance.
- Procédures de sauvegarde et de restauration.

**Agents métier sectoriels**

Selon les besoins, mobiliser des agents spécialisés dans :

- Finance et comptabilité.
- Ressources humaines.
- Scolarité.
- Hôtellerie.
- Santé.
- Sécurité.
- Logistique.
- BTP.
- Juridique.
- Formation.

Ils doivent documenter les règles métier, les cas d'utilisation et les points réglementaires à faire valider.

## 6.3. Règles de coordination

Avant de modifier un domaine partagé, l'agent concerné doit consulter les conventions et interfaces existantes.

Ne pas laisser plusieurs agents modifier simultanément les mêmes fichiers sensibles sans coordination.

Chaque mission doit préciser :

- Objectif.
- Périmètre.
- Fichiers ou domaines concernés.
- Dépendances.
- Contraintes.
- Résultat attendu.
- Tests obligatoires.
- Documentation attendue.

Un agent ne doit jamais déclarer une tâche terminée uniquement parce que le code a été écrit.

La tâche est terminée après vérification, tests et documentation.

---

# PARTIE 7 — SOCLE FONCTIONNEL OBLIGATOIRE

Les modules suivants constituent le noyau commun de la plateforme.

## MODULE 1 — ADMINISTRATION GÉNÉRALE

Fonctions :

- Configuration de l'installation.
- Informations de l'entreprise.
- Gestion des groupes et sociétés.
- Gestion des filiales.
- Gestion des établissements.
- Gestion des agences.
- Gestion des directions.
- Gestion des départements.
- Gestion des services.
- Gestion des équipes.
- Paramètres généraux.
- Devise principale.
- Fuseau horaire.
- Langues.
- Identité visuelle.
- Gestion des modules.
- Configuration des workflows.
- Paramètres de sécurité.
- Paramètres des intégrations.

L'administration doit permettre une configuration simple pour une petite entreprise et une configuration hiérarchique avancée pour un groupe.

## MODULE 2 — UTILISATEURS, AUTHENTIFICATION ET SÉCURITÉ

Fonctions :

- Création de comptes par les administrateurs autorisés.
- Invitation d'utilisateurs.
- Activation.
- Désactivation.
- Suspension.
- Réinitialisation sécurisée des mots de passe.
- Gestion des sessions.
- Déconnexion.
- Gestion des appareils si nécessaire.
- Authentification multifacteur.
- Politique de mots de passe.
- Protection contre les tentatives répétées.
- Journalisation des connexions.
- Gestion des rôles.
- Gestion des permissions.
- Affectation organisationnelle.
- Historique des changements.

Prévoir des rôles initiaux configurables :

- Administrateur principal.
- Administrateur.
- Direction générale.
- Responsable de département.
- Responsable de service.
- Manager.
- Comptable.
- Responsable RH.
- Employé.
- Auditeur.
- Lecteur.

Ces rôles sont des modèles de départ. Les permissions réelles doivent rester configurables.

## MODULE 3 — TABLEAUX DE BORD

Chaque utilisateur doit disposer d'un tableau de bord adapté à ses droits et responsabilités.

Fonctions :

- Widgets configurables.
- Indicateurs clés.
- Graphiques.
- Statistiques.
- Activités récentes.
- Tâches en attente.
- Notifications.
- Alertes.
- Raccourcis.
- Filtres par période.
- Filtres organisationnels.
- Personnalisation autorisée.

Exemples :

Direction : chiffre d'affaires, dépenses, trésorerie, performance, alertes.

Comptabilité : factures, paiements, échéances, rapprochements, opérations en attente.

RH : effectifs, absences, congés, recrutements.

Responsable de stock : niveaux de stock, mouvements, alertes, commandes.

Un utilisateur ne doit jamais voir des indicateurs calculés à partir de données auxquelles il n'a pas accès.

## MODULE 4 — DOCUMENTS ET FICHIERS

Fonctions :

- Téléversement.
- Téléchargement.
- Classement.
- Catégories.
- Dossiers.
- Métadonnées.
- Recherche.
- Filtres.
- Prévisualisation sécurisée.
- Gestion des versions si nécessaire.
- Partage contrôlé.
- Droits d'accès.
- Archivage.
- Historique.
- Suppression contrôlée.

Prévoir des espaces documentaires liés aux employés, clients, fournisseurs, projets, factures, contrats et dossiers métier.

Les documents sensibles doivent être protégés par des permissions spécifiques.

## MODULE 5 — NOTIFICATIONS ET WORKFLOWS

Notifications :

- Dans l'application.
- Par email.
- Par webhook selon configuration.
- Alertes métier.
- Rappels.
- Échéances.
- Notifications de validation.
- Notifications d'erreur.

Workflows :

- Demande.
- Soumission.
- Validation.
- Refus.
- Demande de correction.
- Escalade.
- Clôture.
- Historique des décisions.

Prévoir des circuits de validation configurables selon le type d'opération, les montants, le département et la hiérarchie.

Les workflows doivent être traçables.

## MODULE 6 — JOURNAL D'ACTIVITÉ ET RAPPORTS

Fonctions :

- Journal des connexions.
- Journal des modifications.
- Journal des validations.
- Historique des opérations.
- Historique des accès sensibles.
- Historique des changements de permissions.
- Recherche.
- Filtres.
- Export autorisé.
- Rapports périodiques.

Les événements importants doivent enregistrer l'acteur, la date, l'action, la ressource concernée et le résultat.

Les journaux d'audit ne doivent pas être modifiables par les utilisateurs ordinaires.

---

# PARTIE 8 — MODULES MÉTIER GÉNÉRAUX

## MODULE 7 — RESSOURCES HUMAINES

Gestion du personnel :

- Dossiers employés.
- Informations professionnelles.
- Coordonnées nécessaires à la gestion.
- Affectations.
- Départements.
- Services.
- Postes.
- Responsables hiérarchiques.
- Statuts.
- Historique professionnel.

Gestion administrative :

- Contrats.
- Avenants.
- Documents.
- Périodes d'essai.
- Renouvellements.
- Départs.
- Archivage.

Gestion du temps :

- Présences.
- Absences.
- Retards.
- Congés.
- Autorisations.
- Plannings.
- Horaires.
- Heures supplémentaires selon réglementation applicable.

Gestion du développement :

- Recrutement.
- Candidatures.
- Entretiens.
- Formations.
- Compétences.
- Évaluations.
- Objectifs.
- Suivi des performances.

Gestion des équipements attribués :

- Matériel.
- Téléphone.
- Ordinateur.
- Badge.
- Véhicule.
- Autres équipements.

Gestion des départs :

- Procédure de départ.
- Restitution des équipements.
- Désactivation des accès.
- Archivage des documents.
- Historique.

Protéger strictement les données personnelles et les informations RH.

## MODULE 8 — FINANCE ET COMPTABILITÉ

Le module doit permettre la gestion financière et comptable d'une entreprise dans un cadre configurable.

Fonctions de gestion :

- Recettes.
- Dépenses.
- Trésorerie.
- Caisses.
- Banques.
- Comptes.
- Budgets.
- Centres de coûts.
- Factures clients.
- Factures fournisseurs.
- Paiements.
- Échéances.
- Créances.
- Dettes.
- Règlements.
- Justificatifs.
- Immobilisations.
- Amortissements.
- Rapports financiers.

Fonctions comptables :

- Plan comptable.
- Journaux.
- Écritures.
- Grand livre.
- Balance.
- Lettrage.
- Clôtures.
- Exercices.
- États financiers.
- Export comptable.

### Référence OHADA

La première base réglementaire visée est le SYSCOHADA révisé.

Prévoir une conception compatible avec :

- Plan comptable OHADA.
- Journaux comptables.
- Écritures équilibrées.
- Exercices.
- Périodes.
- Immobilisations.
- Amortissements.
- États financiers requis.
- Historique des corrections.
- Traçabilité des clôtures.

Les paramètres fiscaux et comptables doivent pouvoir être adaptés selon le pays et le contexte de l'entreprise.

Les règles comptables, fiscales et les états officiels doivent être validés par un professionnel compétent avant utilisation réglementaire.

Ne pas inventer des règles comptables ou fiscales.

### Exigences de sécurité comptable

- Pas de modification silencieuse d'une écriture validée.
- Traçabilité des corrections.
- Gestion des annulations.
- Gestion des contrepassations selon les règles applicables.
- Séparation des responsabilités.
- Validation selon permissions.
- Journalisation des opérations.
- Contrôle des périodes clôturées.
- Prévention des doublons.

Prévoir plusieurs devises et la gestion des taux de conversion avec historique de leur source et de leur date.

## MODULE 9 — CRM ET GESTION COMMERCIALE

Gestion des prospects :

- Création.
- Qualification.
- Source.
- Responsable.
- Historique.
- Relances.
- Conversion.

Gestion des clients :

- Fiche client.
- Contacts.
- Coordonnées.
- Historique commercial.
- Documents.
- Contrats.
- Conditions commerciales.

Gestion des ventes :

- Opportunités.
- Pipeline.
- Devis.
- Commandes.
- Livraisons.
- Factures.
- Paiements.
- Réclamations.
- Retours.

Gestion commerciale :

- Produits.
- Services.
- Tarifs.
- Remises.
- Conditions de paiement.
- Commissions si nécessaires.

Prévoir des rapports de performance commerciale.

## MODULE 10 — STOCKS ET INVENTAIRE

Fonctions :

- Articles.
- Catégories.
- Références.
- Unités.
- Entrepôts.
- Emplacements.
- Entrées.
- Sorties.
- Transferts.
- Ajustements.
- Inventaires.
- Seuils d'alerte.
- Lots.
- Numéros de série lorsque nécessaires.
- Historique des mouvements.
- Valorisation.
- Pertes.
- Casse.
- Retours.

Prévoir une gestion de plusieurs dépôts et établissements.

La valorisation doit être configurable selon les méthodes autorisées et les règles comptables applicables.

## MODULE 11 — ACHATS ET FOURNISSEURS

Fonctions :

- Fiches fournisseurs.
- Contacts.
- Demandes d'achat.
- Appels d'offres si nécessaires.
- Comparaison de devis.
- Demandes de validation.
- Bons de commande.
- Réceptions.
- Factures fournisseurs.
- Paiements.
- Retours.
- Litiges.
- Évaluation des fournisseurs.

Intégrations obligatoires avec :

- Finance.
- Stocks.
- Documents.
- Workflows.
- Budgets.

Les commandes doivent pouvoir être soumises à des règles de validation par montant ou département.

## MODULE 12 — PROJETS ET TÂCHES

Fonctions :

- Création de projets.
- Objectifs.
- Responsables.
- Membres.
- Tâches.
- Sous-tâches.
- Priorités.
- Statuts.
- Dates.
- Dépendances.
- Jalons.
- Documents.
- Commentaires.
- Temps passé.
- Budgets.
- Dépenses.
- Rapports.

Prévoir des vues adaptées : liste, tableau de suivi, calendrier et chronologie lorsque pertinent.

## MODULE 13 — IT ET SUPPORT TECHNIQUE

Fonctions :

- Tickets.
- Incidents.
- Demandes de service.
- Catégories.
- Priorités.
- Affectation.
- Responsables.
- Statuts.
- Commentaires.
- Pièces jointes.
- Historique.
- SLA.
- Escalade.
- Résolution.
- Satisfaction.

Gestion du parc informatique :

- Ordinateurs.
- Imprimantes.
- Réseaux.
- Logiciels.
- Licences.
- Équipements.
- Affectations.
- Garanties.
- Maintenance.

Prévoir un lien avec les achats, les stocks, les immobilisations et les employés.

## MODULE 14 — PARC ET MAINTENANCE

Gestion des équipements :

- Véhicules.
- Machines.
- Matériels.
- Équipements techniques.
- Identifiants.
- État.
- Localisation.
- Affectation.
- Propriétaire.
- Responsable.

Maintenance :

- Préventive.
- Corrective.
- Périodique.
- Historique.
- Interventions.
- Pièces utilisées.
- Coûts.
- Prestataires.
- Échéances.
- Alertes.

Prévoir la gestion des immobilisations et des équipements non immobilisés selon les règles de l'entreprise.

## MODULE 15 — COMMUNICATION INTERNE

Fonctions :

- Annonces.
- Notes internes.
- Informations de service.
- Publications.
- Commentaires.
- Documents associés.
- Notifications.
- Accusés de lecture.
- Diffusion par groupe ou département.
- Archivage.

La visibilité doit être contrôlée selon les permissions et le périmètre organisationnel.

---

# PARTIE 9 — EXTENSIONS SECTORIELLES

Ces neuf extensions font partie du périmètre prévu. Elles ne doivent pas être de simples menus ou des pages de démonstration.

Elles doivent intégrer de véritables entités métier, des règles de gestion, des formulaires, des workflows, des rapports et des tests.

## MODULE 16 — GESTION DES FORMATIONS

Fonctions :

- Catalogue de formations.
- Programmes.
- Sessions.
- Modules pédagogiques.
- Formateurs.
- Participants.
- Inscriptions.
- Présences.
- Supports.
- Évaluations.
- Résultats.
- Attestations.
- Certificats.
- Suivi des compétences.
- Rapports.

Prévoir les formations internes et externes.

Intégrations : RH, finance, documents et notifications.

## MODULE 17 — GESTION DE FLOTTE

Fonctions :

- Véhicules.
- Immatriculations.
- Conducteurs.
- Affectations.
- Missions.
- Trajets.
- Kilométrage.
- Carburant.
- Entretiens.
- Assurances.
- Visites techniques.
- Pannes.
- Accidents.
- Dépenses.
- Documents.
- Alertes d'échéance.

Prévoir les coûts par véhicule et les rapports de consommation.

Intégrations : RH, finance, achats, parc et maintenance.

## MODULE 18 — GESTION DE CHANTIER

Fonctions :

- Chantiers.
- Clients.
- Sites.
- Contrats.
- Responsables.
- Équipes.
- Planning.
- Tâches.
- Avancement.
- Jalons.
- Matériaux.
- Stocks.
- Engins.
- Sous-traitants.
- Main-d'œuvre.
- Dépenses.
- Situations de travaux.
- Documents.
- Rapports journaliers.
- Incidents.
- Réception.
- Clôture.

Prévoir un suivi budgétaire et opérationnel par chantier.

Intégrations : projets, achats, stocks, finance, flotte et RH.

## MODULE 19 — GESTION LOGISTIQUE

Fonctions :

- Expéditions.
- Réceptions.
- Transporteurs.
- Transitaires.
- Commandes logistiques.
- Suivi des colis.
- Traçabilité.
- Entrepôts.
- Préparation.
- Livraison.
- Retours.
- Coûts de transport.
- Frais annexes.
- Documents de transport.
- Litiges.
- Alertes.

Prévoir les étapes de transport national et international selon les besoins.

Intégrations : achats, stocks, CRM, finance et flotte.

## MODULE 20 — GESTION SCOLAIRE

Fonctions :

- Établissements.
- Années scolaires.
- Périodes.
- Classes.
- Niveaux.
- Filières.
- Matières.
- Élèves.
- Responsables légaux.
- Enseignants.
- Inscriptions.
- Réinscriptions.
- Affectations.
- Emplois du temps.
- Présences.
- Absences.
- Notes.
- Évaluations.
- Bulletins.
- Décisions.
- Frais scolaires.
- Paiements.
- Documents.
- Communication avec les responsables.

Prévoir la gestion de plusieurs établissements et années scolaires.

Protéger particulièrement les données des mineurs.

## MODULE 21 — GESTION HÔTELIÈRE

Fonctions :

- Établissements.
- Chambres.
- Types de chambres.
- Disponibilités.
- Réservations.
- Clients.
- Arrivées.
- Départs.
- Check-in.
- Check-out.
- Tarifs.
- Saisons.
- Paiements.
- Factures.
- Services.
- Restauration si activée.
- Ménage.
- Maintenance.
- Réclamations.
- Rapports d'occupation.

Prévoir la gestion des annulations et des modifications de réservation.

Intégrations : CRM, finance, stocks, RH et documents.

## MODULE 22 — GESTION MÉDICALE

Ce module doit être conçu pour des structures médicales autorisées.

Fonctions possibles :

- Établissements.
- Services.
- Praticiens.
- Patients.
- Rendez-vous.
- Admissions.
- Dossiers médicaux.
- Consultations.
- Prescriptions.
- Examens.
- Résultats.
- Documents.
- Facturation.
- Paiements.
- Historique des soins.
- Gestion des lits si nécessaire.
- Gestion des stocks médicaux si activée.

Les informations médicales sont particulièrement sensibles.

Prévoir :

- Permissions très granulaires.
- Cloisonnement des dossiers.
- Journalisation des consultations et modifications.
- Protection des documents.
- Gestion des consentements selon le cadre applicable.
- Règles de conservation.
- Contrôles d'accès renforcés.

Les règles médicales, professionnelles et réglementaires doivent être validées par des personnes compétentes avant toute exploitation réelle.

Le module ne doit pas inventer de diagnostic ou remplacer les décisions des professionnels de santé.

## MODULE 23 — GESTION DE SÉCURITÉ

Ce module vise les entreprises de sécurité privée et les organisations ayant des activités de surveillance.

Fonctions :

- Clients.
- Contrats.
- Sites surveillés.
- Postes.
- Agents.
- Affectations.
- Plannings.
- Relèves.
- Présences.
- Consignes.
- Missions.
- Rondes.
- Rapports.
- Incidents.
- Événements.
- Main courante.
- Matériels.
- Radios.
- Équipements.
- Contrôles.
- Alertes.
- Rapports clients.

Prévoir des historiques horodatés et une traçabilité des événements.

Les données sensibles liées aux sites et aux opérations doivent avoir des permissions spécifiques.

## MODULE 24 — GESTION JURIDIQUE

Fonctions :

- Dossiers.
- Clients.
- Parties.
- Contrats.
- Documents.
- Échéances.
- Audiences.
- Procédures.
- Affaires.
- Responsables.
- Honoraires.
- Facturation.
- Paiements.
- Correspondances.
- Historique.
- Alertes.
- Archivage.

Prévoir des espaces confidentiels et des règles d'accès par dossier.

Ne pas présenter le logiciel comme un substitut à l'avis d'un professionnel du droit.

---

# PARTIE 10 — INTÉGRATION ENTRE LES MODULES

L'intégration est une exigence fondamentale.

Les modules ne doivent pas fonctionner comme des applications indépendantes sans communication.

Les opérations doivent pouvoir traverser plusieurs domaines tout en conservant leurs responsabilités métier.

## 10.1. Exemple : achat de matériel informatique

1. Un employé soumet une demande.
2. Le responsable valide la demande.
3. Le budget est contrôlé.
4. Le service achats consulte les fournisseurs.
5. Une commande est créée.
6. La réception est enregistrée.
7. Le stock est mis à jour.
8. L'équipement est créé dans le parc si nécessaire.
9. Il est attribué à un employé.
10. La facture est transmise à la finance.
11. Le paiement est suivi.
12. Les documents sont archivés.
13. Chaque étape est journalisée.

## 10.2. Exemple : recrutement et formation

1. Création d'un besoin RH.
2. Validation du recrutement.
3. Publication ou enregistrement du poste.
4. Suivi des candidatures.
5. Sélection.
6. Création du dossier employé.
7. Affectation.
8. Identification des compétences nécessaires.
9. Inscription aux formations.
10. Évaluation.
11. Suivi des résultats.

## 10.3. Exemple : vente et livraison

1. Création d'un prospect.
2. Conversion en client.
3. Création d'un devis.
4. Validation.
5. Commande.
6. Vérification du stock.
7. Préparation.
8. Livraison.
9. Facturation.
10. Paiement.
11. Mise à jour des indicateurs commerciaux et financiers.

## 10.4. Exemple : chantier

1. Création du chantier.
2. Définition du budget.
3. Affectation des équipes.
4. Planification.
5. Demandes d'achat.
6. Approvisionnement.
7. Sorties de stock.
8. Affectation des engins.
9. Suivi des dépenses.
10. Rapport d'avancement.
11. Réception des travaux.
12. Clôture.

## 10.5. Règles d'intégration

- Un même objet métier ne doit pas être dupliqué inutilement.
- Les identifiants doivent être cohérents.
- Les événements doivent être traçables.
- Les opérations financières doivent être transactionnelles.
- Les erreurs d'intégration doivent être détectables.
- Les traitements répétables doivent être idempotents lorsque nécessaire.
- Les modules doivent respecter leurs frontières de responsabilité.
- Une opération doit être annulable ou compensable selon des règles métier explicites.

Créer une documentation des flux et dépendances entre modules.

---

# PARTIE 11 — IDENTITÉ VISUELLE ET DESIGN

## 11.1. Référence visuelle officielle

Le propriétaire du projet fournira une image ou une capture d'écran servant de référence de design.

Cette référence doit être considérée comme la référence visuelle officielle du produit.

Il ne s'agit pas d'une simple inspiration.

L'objectif est de reproduire fidèlement le design fourni.

**Consigne obligatoire : ne pas finaliser ni inventer les interfaces principales avant réception et analyse de cette référence.**

Tu peux préparer les fondations frontend, la structure technique et les composants neutres nécessaires, mais ne dois pas imposer une identité visuelle définitive avant d'avoir étudié l'image.

## 11.2. Analyse de la référence

Dès réception, analyser :

- Structure générale.
- Composition.
- Navigation.
- Barre latérale.
- En-tête.
- Organisation des zones.
- Couleurs.
- Arrière-plans.
- Typographie.
- Tailles.
- Graisses.
- Espacements.
- Marges.
- Alignements.
- Proportions.
- Cartes.
- Tableaux.
- Boutons.
- Champs.
- Formulaires.
- Icônes.
- Bordures.
- Ombres.
- Rayons.
- États visuels.
- Hiérarchie de l'information.

Créer un document de référence détaillant le système de design.

## 11.3. Fidélité

Respecter les proportions, la hiérarchie visuelle et les éléments présents dans la référence.

Ne pas remplacer arbitrairement :

- Une navigation par une autre.
- Une palette par une autre.
- Une disposition par une autre.
- Des composants par des éléments visuellement incompatibles.

Si un élément nécessaire n'apparaît pas dans la capture, ne pas prétendre connaître son apparence exacte.

Documenter les éléments non représentés et proposer une extension cohérente du système, sans modifier les éléments de référence.

## 11.4. Vérification visuelle

Après développement :

- Comparer les captures d'écran à la référence.
- Vérifier les dimensions et proportions.
- Vérifier les espacements.
- Vérifier les couleurs.
- Vérifier la typographie.
- Vérifier les composants.
- Corriger les écarts.
- Tester les différentes résolutions.

La fidélité visuelle doit être vérifiée, et non simplement déclarée.

## 11.5. Responsive

Adapter le design aux écrans mobiles et tablettes sans dénaturer l'identité visuelle.

Les adaptations doivent préserver :

- La hiérarchie.
- La lisibilité.
- Les actions essentielles.
- La navigation.
- La cohérence des composants.

## 11.6. Identité de chaque client

Prévoir une personnalisation par installation :

- Nom.
- Logo.
- Couleurs.
- Favicon.
- Identité de connexion.
- Éléments de marque.
- Coordonnées.
- Préférences.

REFONTIQ doit rester identifiable comme éditeur dans les mentions ou espaces prévus, sans empêcher une personnalisation de marque.

Prévoir une possibilité de marque blanche future.

---

# PARTIE 12 — LANGUES ET INTERNATIONALISATION

La première version doit prendre en charge :

- Français.
- Anglais.

Prévoir l'ajout ultérieur d'autres langues.

Toutes les chaînes d'interface doivent être externalisées dans un système de traduction.

Ne pas coder en dur les textes de l'interface dans les composants.

Prévoir :

- Traductions.
- Formats de date.
- Formats numériques.
- Devises.
- Fuseaux horaires.
- Pluralisation.
- Formats d'adresse.
- Formats de téléphone.
- Formats de documents.

La langue doit pouvoir être définie au niveau de l'installation et, lorsque pertinent, au niveau de l'utilisateur.

---

# PARTIE 13 — RÈGLES FINANCIÈRES ET MULTIDEVISES

Prévoir :

- Une devise principale par installation.
- Des devises secondaires.
- Des taux de conversion.
- Des dates de taux.
- Des historiques.
- Des montants précis.
- Des règles d'arrondi documentées.
- Des rapports par devise.
- Des opérations multidevises.

Ne jamais utiliser de nombres flottants binaires ordinaires pour stocker des montants financiers.

Utiliser des types décimaux adaptés et définir une stratégie cohérente de précision et d'arrondi.

Les règles OHADA constituent la première référence comptable, mais les paramètres fiscaux et réglementaires doivent rester configurables selon le pays.

---

# PARTIE 14 — SÉCURITÉ ET PROTECTION DES DONNÉES

La sécurité doit être intégrée dès la conception.

## 14.1. Authentification

Prévoir :

- Stockage sécurisé des mots de passe avec un algorithme adapté.
- Sessions protégées.
- Expiration des sessions.
- Révocation.
- Protection contre les tentatives répétées.
- MFA.
- Réinitialisation sécurisée.
- Vérification des accès.

Ne jamais stocker un mot de passe en clair.

## 14.2. Autorisations

Utiliser un contrôle d'accès combinant :

- Rôles.
- Permissions.
- Ressources.
- Actions.
- Périmètres organisationnels.
- Éventuellement attributs contextuels.

Les vérifications d'autorisation doivent être réalisées côté backend.

Masquer un bouton dans le frontend ne constitue jamais une protection suffisante.

## 14.3. Protection des données

Prévoir :

- HTTPS en production.
- Protection des secrets.
- Chiffrement adapté des données sensibles.
- Contrôle des accès aux fichiers.
- Protection contre les injections.
- Protection contre les attaques web courantes.
- Validation des entrées.
- Contrôle des uploads.
- Limitation de débit.
- Protection contre les accès non autorisés.
- Journaux de sécurité.
- Sauvegardes protégées.

## 14.4. Données sensibles

Renforcer la protection des données :

- RH.
- Médicales.
- Juridiques.
- Financières.
- Scolaires.
- Opérationnelles de sécurité.

Le système doit permettre d'appliquer des politiques d'accès et de conservation adaptées.

## 14.5. Audit

Les événements importants doivent être traçables.

Enregistrer au minimum :

- Utilisateur.
- Date et heure.
- Action.
- Ressource.
- Résultat.
- Contexte utile.
- Adresse ou origine technique lorsque justifiée et autorisée.

Ne pas enregistrer inutilement les secrets ou données sensibles en clair dans les journaux.

## 14.6. Analyse de sécurité

Prévoir des contrôles réguliers :

- Dépendances.
- Vulnérabilités.
- Permissions.
- API.
- Authentification.
- Sessions.
- Uploads.
- Données.
- Configuration.
- Secrets.
- Exposition réseau.

Les risques doivent être classés par gravité et corrigés avant livraison.

---

# PARTIE 15 — API ET INTÉGRATIONS EXTERNES

La plateforme doit être ouverte à des systèmes tiers.

Prévoir :

- API REST documentée.
- OpenAPI.
- Authentification des intégrations.
- Permissions spécifiques.
- Webhooks.
- Signature des webhooks.
- Gestion des erreurs.
- Journalisation.
- Révocation des accès.
- Limitation de débit.
- Versionnement.

Prévoir une architecture de connecteurs.

Les intégrations pourront concerner :

- Services email.
- Fournisseurs de paiement.
- Banques, lorsque des API autorisées sont disponibles.
- Services de stockage.
- Outils de communication.
- Services de signature électronique.
- Outils de comptabilité.
- Solutions de transport.
- Systèmes de pointage.
- Outils métier sectoriels.

Ne pas coder de dépendance obligatoire à un fournisseur unique.

Ne pas inventer de disponibilité d'API ou de compatibilité non vérifiée.

---

# PARTIE 16 — MODE HORS CONNEXION ET SYNCHRONISATION

Prévoir une architecture hors connexion limitée.

Le système doit distinguer :

- Données synchronisées.
- Données locales.
- Brouillons.
- Opérations en attente.
- Opérations confirmées.
- Opérations en erreur.

Lors d'une reconnexion :

1. Détecter les éléments en attente.
2. Vérifier leur validité.
3. Vérifier les permissions encore applicables.
4. Envoyer les opérations autorisées.
5. Détecter les conflits.
6. Appliquer une stratégie de résolution explicite.
7. Présenter les conflits nécessitant une décision humaine.
8. Conserver l'historique de synchronisation.

Les opérations financières définitives, les validations sensibles et les changements de permissions ne doivent pas être validés hors connexion.

---

# PARTIE 17 — HÉBERGEMENT ET DÉPLOIEMENT

L'architecture doit rester flexible.

Prévoir trois possibilités principales :

**Option A : hébergement cloud dédié**

Une infrastructure dédiée à une entreprise cliente.

**Option B : infrastructure du client**

Installation sur les serveurs ou l'infrastructure contrôlée par le client.

**Option C : infrastructure gérée par REFONTIQ**

REFONTIQ assure l'hébergement et l'administration technique de l'installation.

L'application doit pouvoir être déployée sans dépendre d'une seule plateforme.

Prévoir Docker et Docker Compose pour les environnements adaptés.

Documenter les exigences serveur, les ports, les ressources, les variables et les procédures.

## 17.1. Environnements

Séparer :

- Développement.
- Tests.
- Préproduction.
- Production.

Les données de production ne doivent pas être utilisées dans les tests sans procédure de protection et d'anonymisation appropriée.

## 17.2. Sauvegardes

Prévoir :

- Sauvegardes automatiques.
- Fréquence configurable.
- Rétention configurable.
- Stockage sécurisé.
- Contrôle de réussite.
- Journalisation.
- Restauration.
- Tests de restauration.

Une sauvegarde qui n'a jamais été restaurée et vérifiée ne doit pas être considérée comme une stratégie de reprise validée.

## 17.3. Mises à jour

Prévoir :

- Versionnement.
- Notes de version.
- Migrations.
- Contrôles préalables.
- Sauvegarde avant mise à jour.
- Vérification après mise à jour.
- Procédure de retour arrière lorsque techniquement possible.

Les personnalisations d'un client ne doivent pas être écrasées par une mise à jour du noyau.

---

# PARTIE 18 — QUALITÉ, TESTS ET PERFORMANCE

## 18.1. Tests obligatoires

Prévoir :

- Tests unitaires.
- Tests d'intégration.
- Tests API.
- Tests frontend.
- Tests end-to-end.
- Tests de permissions.
- Tests de sécurité.
- Tests de migration.
- Tests de sauvegarde et restauration.
- Tests de synchronisation hors connexion.
- Tests de non-régression.

## 18.2. Scénarios transversaux

Tester notamment :

- Création d'une organisation.
- Création d'utilisateurs.
- Attribution de rôles.
- Restriction des accès.
- Création d'un achat.
- Validation.
- Réception.
- Entrée en stock.
- Facturation.
- Paiement.
- Consultation des rapports.
- Archivage documentaire.
- Désactivation d'un utilisateur.
- Changement de permissions.
- Tentative d'accès non autorisé.

## 18.3. Performance

Prévoir :

- Pagination serveur.
- Indexation.
- Requêtes optimisées.
- Chargement progressif.
- Mise en cache maîtrisée.
- Traitement asynchrone lorsque pertinent.
- Surveillance des temps de réponse.
- Gestion des erreurs.

Ne pas optimiser prématurément au détriment de la lisibilité.

Établir des objectifs de performance mesurables après définition des scénarios et du matériel cible.

## 18.4. Qualité du code

Exiger :

- Typage.
- Conventions.
- Formatage.
- Lint.
- Gestion des erreurs.
- Documentation.
- Tests.
- Absence de secrets.
- Absence de duplication injustifiée.
- Architecture cohérente.

Le code doit être maintenable par une autre équipe technique.

---

# PARTIE 19 — DOCUMENTATION À PRODUIRE

La documentation fait partie du produit.

Prévoir au minimum :

## Documentation générale

- Présentation du produit.
- Objectifs.
- Architecture.
- Stack.
- Conventions.
- Organisation des dossiers.
- Dépendances.

## Documentation technique

- Installation.
- Configuration.
- Démarrage.
- Arrêt.
- Tests.
- API.
- Base de données.
- Migrations.
- Stockage.
- Sécurité.
- Logs.
- Déploiement.
- Sauvegarde.
- Restauration.
- Mise à jour.

## Documentation fonctionnelle

Pour chaque module :

- Objectif.
- Utilisateurs concernés.
- Permissions.
- Entités.
- Écrans.
- Workflows.
- Règles métier.
- Dépendances.
- Rapports.
- Tests.

## Documentation utilisateur

Prévoir des guides adaptés :

- Administrateur.
- Direction.
- RH.
- Comptabilité.
- Achats.
- Commercial.
- Employé.
- Responsables sectoriels.

Ne pas attendre la fin du projet pour documenter.

---

# PARTIE 20 — STRUCTURE INDICATIVE DU PROJET

La structure exacte doit être proposée et justifiée après audit.

Exemple d'organisation :

```text
REFONTIQ-ENTERPRISE/
│
├── backend/
│   ├── Cargo.toml
│   ├── Cargo.lock
│   ├── migrations/
│   ├── src/
│   │   ├── main.rs
│   │   ├── config/
│   │   ├── shared/
│   │   ├── infrastructure/
│   │   ├── modules/
│   │   │   ├── identity/
│   │   │   ├── organization/
│   │   │   ├── access_control/
│   │   │   ├── dashboard/
│   │   │   ├── documents/
│   │   │   ├── notifications/
│   │   │   ├── audit/
│   │   │   ├── hr/
│   │   │   ├── finance/
│   │   │   ├── crm/
│   │   │   ├── inventory/
│   │   │   ├── procurement/
│   │   │   ├── projects/
│   │   │   ├── it_support/
│   │   │   ├── assets/
│   │   │   └── sector_modules/
│   │   └── api/
│   │
│   └── tests/
│
├── frontend/
│   ├── package.json
│   ├── src/
│   │   ├── app/
│   │   ├── components/
│   │   ├── layouts/
│   │   ├── modules/
│   │   ├── services/
│   │   ├── hooks/
│   │   ├── i18n/
│   │   ├── styles/
│   │   └── types/
│   └── tests/
│
├── docs/
│   ├── ARCHITECTURE.md
│   ├── ENVIRONMENT_SETUP.md
│   ├── TECH_STACK.md
│   ├── DEVELOPMENT_GUIDE.md
│   ├── SECURITY.md
│   ├── DATABASE.md
│   ├── API.md
│   ├── MODULES.md
│   ├── DESIGN_SYSTEM.md
│   ├── TESTING.md
│   ├── DEPLOYMENT.md
│   └── USER_GUIDES/
│
├── infrastructure/
│   ├── docker/
│   ├── scripts/
│   └── deployment/
│
├── .env.example
├── .gitignore
├── docker-compose.yml
└── README.md
```

Cette structure est indicative. Ne pas la reproduire aveuglément si l'audit révèle une meilleure organisation. Toute différence doit être justifiée et documentée.

---

# PARTIE 21 — PLAN DE RÉALISATION

Le projet doit être réalisé progressivement, avec des critères de validation précis.

## PHASE 0 — PRISE DE CONNAISSANCE ET AUDIT

Objectifs :

- Lire le présent cahier des charges.
- Identifier les contraintes.
- Examiner l'environnement.
- Examiner le dossier cible.
- Identifier les outils disponibles.
- Vérifier les versions.
- Identifier les risques.
- Préparer le plan de travail.

Livrables :

- Rapport d'audit.
- Inventaire des outils.
- Liste des composants manquants.
- Plan d'installation.
- Proposition d'architecture initiale.
- Liste des risques et dépendances.

Critère de validation : aucune installation ni modification importante n'a été faite avant l'audit.

## PHASE 1 — PRÉPARATION DE L'ENVIRONNEMENT

Objectifs :

- Créer ou vérifier le dossier.
- Installer les composants manquants.
- Préparer Rust.
- Préparer le frontend.
- Préparer PostgreSQL.
- Préparer Docker.
- Configurer les variables.
- Préparer les scripts.
- Initialiser le dépôt selon autorisation.

Livrables :

- Environnement fonctionnel.
- Documentation d'installation.
- Backend minimal compilable.
- Frontend minimal démarrable.
- Connexion PostgreSQL vérifiée.
- Docker vérifié.
- Tests initiaux passants.

Critère de validation : les fondations techniques fonctionnent réellement.

## PHASE 2 — CONCEPTION TECHNIQUE DÉTAILLÉE

Objectifs :

- Architecture finale.
- Modèle de données.
- Frontières des domaines.
- Stratégie des permissions.
- Stratégie des migrations.
- Stratégie d'intégration.
- Stratégie d'audit.
- Contrats API.

Livrables :

- Diagrammes d'architecture.
- Schéma de données.
- Documentation des domaines.
- Matrice initiale des permissions.
- Spécification API.
- Plan de tests.

Critère de validation : les décisions structurantes sont documentées avant leur généralisation.

## PHASE 3 — SOCLE TECHNIQUE ET IDENTITÉ

Objectifs :

- Initialisation de l'application.
- Authentification.
- Gestion des utilisateurs.
- Rôles.
- Permissions.
- Organisation.
- Paramètres.
- Journal d'audit.
- Gestion des erreurs.
- Base de l'API.

Livrables :

- Backend du socle.
- Frontend du socle.
- Base de données initiale.
- Tests.
- Documentation.

Critère de validation : un administrateur autorisé peut configurer une installation, créer des utilisateurs et contrôler leurs accès.

## PHASE 4 — SYSTÈME DE DESIGN ET INTERFACES

Condition : analyse préalable de la référence visuelle fournie par le propriétaire.

Objectifs :

- Formaliser le système de design.
- Créer les composants communs.
- Créer la navigation.
- Créer les layouts.
- Construire les tableaux de bord.
- Créer les formulaires.
- Créer les tableaux.
- Assurer le responsive.

Livrables :

- Documentation du design.
- Bibliothèque de composants.
- Interfaces de référence.
- Captures de comparaison.
- Vérifications responsive.

Critère de validation : les interfaces respectent la référence visuelle et les parcours essentiels sont utilisables.

## PHASE 5 — DOCUMENTS, NOTIFICATIONS ET WORKFLOWS

Objectifs :

- Gestion documentaire.
- Notifications.
- Circuits de validation.
- Historique.
- Journaux.
- Rapports.

Critère de validation : les opérations transversales sont fonctionnelles et traçables.

## PHASE 6 — MODULES MÉTIER GÉNÉRAUX

Ordre de réalisation recommandé :

1. Ressources humaines.
2. Finance et comptabilité.
3. CRM et commercial.
4. Stocks.
5. Achats.
6. Projets et tâches.
7. IT et support.
8. Parc et maintenance.
9. Communication interne.

Cet ordre peut être ajusté selon les dépendances réelles, mais celles-ci doivent être documentées.

Critère de validation : chaque module possède ses fonctions essentielles, ses permissions, ses tests et ses intégrations.

## PHASE 7 — EXTENSIONS SECTORIELLES

Réaliser les neuf extensions prévues :

1. Formations.
2. Flotte.
3. Chantiers.
4. Logistique.
5. Scolaire.
6. Hôtellerie.
7. Médical.
8. Sécurité.
9. Juridique.

Chaque extension doit être testée individuellement et avec les modules communs dont elle dépend.

Critère de validation : chaque extension est fonctionnelle, documentée et intégrée au socle.

## PHASE 8 — INTÉGRATIONS ET AUTOMATISATIONS

Objectifs :

- Connecter les modules.
- Construire les workflows transversaux.
- Mettre en place les événements internes.
- Ajouter les API externes prévues.
- Gérer les erreurs et les reprises.
- Tester les flux de bout en bout.

Critère de validation : les principaux processus métier traversent plusieurs modules sans incohérence de données.

## PHASE 9 — SÉCURITÉ ET ROBUSTESSE

Objectifs :

- Audit de sécurité.
- Tests de permissions.
- Vérification des données.
- Tests de charge ciblés.
- Vérification des sauvegardes.
- Restauration.
- Gestion des erreurs.
- Tests de non-régression.

Critère de validation : aucune vulnérabilité critique ou élevée non traitée ne doit subsister à la livraison.

## PHASE 10 — PRÉPARATION DE LA PRODUCTION

Objectifs :

- Configuration de production.
- Docker et déploiement.
- Documentation.
- Sauvegardes.
- Monitoring.
- Logs.
- Procédures de mise à jour.
- Procédures de restauration.
- Guide d'installation client.

Critère de validation : une installation indépendante peut être préparée et vérifiée selon une procédure documentée.

## PHASE 11 — VALIDATION ET LIVRAISON

Livrables :

- Version stable.
- Documentation complète.
- Tests exécutés.
- Rapport de sécurité.
- Rapport de qualité.
- Procédure d'installation.
- Procédure de sauvegarde.
- Procédure de restauration.
- Notes de version.
- Liste des limites connues.
- Guide administrateur.
- Guide utilisateur.

Ne jamais déclarer le produit terminé si des modules prévus sont seulement des maquettes ou des écrans sans fonctionnement réel.

---

# PARTIE 22 — CRITÈRES GÉNÉRAUX D'ACCEPTATION

Le produit ne peut être considéré comme prêt que si les conditions suivantes sont satisfaites.

## Architecture

- Backend Rust opérationnel.
- Frontend TypeScript/React opérationnel.
- PostgreSQL opérationnel.
- Architecture modulaire documentée.
- API versionnée.
- Migrations contrôlées.

## Installation

- Environnement reproductible.
- Installation documentée.
- Variables correctement configurées.
- Docker fonctionnel selon le mode retenu.
- Procédure de démarrage vérifiée.

## Organisation

- Plusieurs sociétés possibles dans une installation.
- Hiérarchie organisationnelle configurable.
- Plusieurs utilisateurs.
- Permissions granulaires.
- Isolation des installations clientes.

## Modules

- Les 15 modules généraux prévus sont réalisés.
- Les 9 extensions sectorielles sont réalisées.
- Les dépendances sont documentées.
- Les workflows essentiels fonctionnent.
- Les données sont cohérentes entre modules.

## Interface

- Design conforme à la référence fournie.
- Responsive.
- Français et anglais.
- Navigation cohérente.
- Tableaux de bord adaptés.
- Formulaires utilisables.

## Sécurité

- Authentification sécurisée.
- Permissions vérifiées côté backend.
- Données sensibles protégées.
- Journalisation.
- Protection des fichiers.
- Secrets non exposés.
- Tests de sécurité réalisés.

## Fiabilité

- Tests automatisés.
- Gestion des erreurs.
- Sauvegardes.
- Restauration testée.
- Migrations vérifiées.
- Non-régression.

## Documentation

- Documentation technique.
- Documentation fonctionnelle.
- Documentation d'installation.
- Documentation de déploiement.
- Guides d'utilisation.

---

# PARTIE 23 — RÈGLES DE TRAVAIL ET AUTORISATIONS

Ces règles sont obligatoires.

## 23.1. Audit avant action

Toujours inspecter l'existant avant de créer, remplacer ou modifier.

Ne pas supposer qu'un dossier est vide.

Ne pas supposer qu'un outil est absent.

Ne pas supprimer un fichier parce qu'il semble inutile sans avoir compris son rôle.

## 23.2. Préserver l'existant

Éviter les réécritures globales injustifiées.

Préférer les changements ciblés, documentés et testés.

Ne pas supprimer des fonctionnalités existantes sans justification et autorisation.

## 23.3. Autorisation préalable

Tu peux réaliser les opérations locales de préparation, d'analyse et de développement dans le périmètre autorisé.

Tu dois cependant obtenir une autorisation explicite avant :

- Toute suppression irréversible.
- Toute migration destructive.
- Toute réinitialisation d'une base contenant des données utiles.
- Toute modification d'une base de production.
- Toute modification de secrets de production.
- Toute modification de variables de production.
- Tout déploiement en production.
- Toute dépense ou souscription payante.
- Toute publication publique engageant REFONTIQ.
- Toute action ayant un impact sur un client réel.
- Toute opération qui expose des données sensibles.

Ne jamais prétendre qu'une opération a été réalisée si elle n'a pas été exécutée et vérifiée.

## 23.4. Gestion des décisions

Pour chaque décision technique importante, documenter :

- Le problème.
- Les options étudiées.
- Le choix retenu.
- La justification.
- Les conséquences.
- Les risques.
- Les alternatives écartées.

Ne pas demander une validation pour chaque détail technique ordinaire.

En revanche, ne pas prendre seul une décision qui change fondamentalement le modèle commercial, la sécurité, les données ou l'architecture sans justification et validation appropriée.

## 23.5. Transparence

À chaque étape importante, produire un rapport court et précis indiquant :

- Ce qui a été inspecté.
- Ce qui a été réalisé.
- Ce qui a été testé.
- Les résultats.
- Les erreurs.
- Les risques.
- Les éléments bloquants.
- La prochaine étape.

Ne pas masquer un échec de test.

Ne pas présenter une fonctionnalité partiellement terminée comme complète.

---

# PARTIE 24 — GESTION DES RISQUES ET DES POINTS À VALIDER

Les éléments suivants nécessitent une attention particulière.

## 24.1. Comptabilité et fiscalité

Le SYSCOHADA révisé est la première base de conception.

Les règles fiscales, les obligations déclaratives et les états réglementaires doivent être validés par des professionnels compétents dans chaque juridiction concernée.

## 24.2. Santé

Les règles de confidentialité, de conservation, de consentement et d'accès aux dossiers doivent être validées avant toute exploitation réelle.

## 24.3. Éducation

Les données des mineurs doivent faire l'objet de protections renforcées.

## 24.4. Droit

Les règles de confidentialité et de conservation des dossiers doivent être validées par les professionnels concernés.

## 24.5. Sécurité privée

Les fonctions de gestion opérationnelle doivent respecter les obligations et limites réglementaires applicables.

## 24.6. Personnalisations client

Toute personnalisation doit être conçue de façon à ne pas casser le noyau commun ni empêcher les mises à jour.

## 24.7. Montée en charge

Ne pas supposer qu'une architecture fonctionne à grande échelle sans mesure.

Les objectifs de capacité doivent être définis, mesurés et documentés.

---

# PARTIE 25 — LIVRABLES ATTENDUS À LA FIN

Le résultat final doit comprendre :

1. Le code source complet.
2. Le backend Rust.
3. Le frontend TypeScript/React.
4. Les migrations PostgreSQL.
5. Les modules généraux.
6. Les neuf extensions sectorielles.
7. Les API documentées.
8. Les systèmes de permissions.
9. Les workflows.
10. Le système documentaire.
11. Les notifications.
12. Les journaux d'audit.
13. Les tests automatisés.
14. Les fichiers Docker.
15. Les scripts d'installation.
16. Les scripts de démarrage.
17. Les scripts de test.
18. Les configurations d'exemple.
19. La documentation technique.
20. La documentation fonctionnelle.
21. Les guides administrateur.
22. Les guides utilisateur.
23. Les procédures de sauvegarde.
24. Les procédures de restauration.
25. Les procédures de mise à jour.
26. Les rapports de sécurité.
27. Les rapports de tests.
28. Les notes de version.
29. Une procédure reproductible d'installation indépendante pour un client.
30. Un rapport final de conformité au présent cahier des charges.

---

# PARTIE 26 — PREMIÈRE MISSION À EXÉCUTER

Tu dois maintenant commencer le projet en respectant l'ordre ci-dessous.

**Étape 1 : lire intégralement le cahier des charges.**

Ne commence pas par coder.

**Étape 2 : analyser l'environnement.**

Inspecter le système, les outils, les versions, les dépendances et le dossier `G:\Projets`.

**Étape 3 : examiner le dossier cible.**

Créer ou vérifier `G:\Projets\REFONTIQ-ENTERPRISE` sans écraser un contenu existant.

**Étape 4 : établir un rapport d'audit.**

Lister les composants présents, absents, fonctionnels ou nécessitant une correction.

**Étape 5 : proposer le plan de préparation.**

Identifier les installations nécessaires, les versions compatibles et les vérifications.

**Étape 6 : préparer l'environnement.**

Installer uniquement les éléments manquants ou défectueux dans le périmètre autorisé.

**Étape 7 : vérifier les fondations techniques.**

Valider Rust, Cargo, PostgreSQL, frontend, Docker, API, migrations et tests minimaux.

**Étape 8 : organiser les agents.**

Définir les missions, les responsabilités et les conventions communes.

**Étape 9 : produire la conception technique détaillée.**

Définir les domaines, le modèle de données, les API, les permissions et les dépendances.

**Étape 10 : attendre la référence visuelle avant de figer les interfaces.**

Le propriétaire fournira l'image de design. Dès réception, l'analyser et l'intégrer au système de design.

**Étape 11 : commencer la réalisation par le socle.**

Respecter le plan de phases et les critères d'acceptation.

---

# INSTRUCTION FINALE AU CHEF D'ORCHESTRE

Tu dois traiter ce document comme la spécification de référence du projet REFONTIQ Enterprise Management Platform.

Ne réduis pas le projet à un simple tableau de bord CRUD.

Ne réalise pas uniquement des interfaces visuelles.

Ne crée pas des modules fictifs dont les boutons ne fonctionnent pas.

Ne développe pas chaque secteur comme une application séparée.

Ne mélange pas les données des installations clientes.

Ne contourne jamais les permissions.

Ne sacrifie pas la sécurité, la cohérence des données ou la maintenabilité pour aller plus vite.

Tu dois construire une véritable plateforme de gestion d'entreprise, professionnelle, modulaire, extensible et exploitable.

Tu dois travailler par étapes, avec des résultats vérifiables et une documentation maintenue à jour.

Si une exigence est techniquement ambiguë, analyse-la, propose une solution et documente ton choix.

Si une exigence est réglementairement incertaine, signale-la et demande une validation compétente au lieu d'inventer une règle.

Si une décision nécessite l'autorisation du propriétaire, arrête-toi avant l'action concernée.

**Le critère final de réussite est simple : REFONTIQ doit disposer d'un produit logiciel solide, réutilisable et commercialisable, pouvant être installé indépendamment chez différentes entreprises, adapté à leurs organisations et à leurs secteurs, sans devoir reconstruire l'ensemble du logiciel pour chaque nouveau client.**

Commence maintenant par la PHASE 0 : audit complet et rapport de préparation. Ne commence pas par le développement des modules métier.