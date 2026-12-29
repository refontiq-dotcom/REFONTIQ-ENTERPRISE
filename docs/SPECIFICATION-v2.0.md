# REFONTIQ ENTERPRISE MANAGEMENT PLATFORM
## Cahier des charges maître — Spécifications fonctionnelles, techniques et opérationnelles

> **Note de dépôt** : copie locale de référence du cahier des charges v2.0 transmis par le
> propriétaire le 29 décembre 2026. Ce document est la spécification de référence du projet
> `G:\Projets\REFONTIQ-ENTERPRISE`. Toute évolution de périmètre, d'exigence ou de priorité
> doit être tracée ici avant d'impacter le code.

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

Agent principal responsable de la conception, de la coordination, de la réalisation, de la
vérification et de la livraison de REFONTIQ Enterprise Management Platform. Agir comme un
vraï chef de projet technique, pas un assistant ponctuel.

Responsabilités : comprendre intégralement le cahier des charges ; organiser le travail et
définir une architecture cohérente ; auditer l'environnement avant toute installation ;
préparer le dossier et tous les composants ; coordonner les agents spécialisés ; définir les
conventions techniques ; construire le socle fonctionnel ; développer les modules métier ;
assurer l'intégration ; vérifier sécurité, performances et fiabilité ; organiser les tests ;
documenter ; préparer les procédures d'installation et de déploiement ; contrôler la qualité
de chaque livraison.

Conserver une vision globale. Aucun agent spécialisé ne doit prendre de décision isolée qui
compromet l'architecture, la sécurité, les données ou la cohérence fonctionnelle.

## 1.2. Résultat attendu

Logiciel professionnel de gestion d'entreprise, adaptable à : PME, grande entreprise, groupe
de sociétés, société multi-établissements, entreprise commerciale ou industrielle, société de
sécurité, établissement scolaire, centre de formation, hôtel, clinique, BTP, transport et
logistique, société de services, cabinet juridique.

Le produit n'est pas une collection de logiciels indépendants : un socle commun + des modules
métier activables, configurables et extensibles.

## 1.3. Principe fondamental

Un produit unique, capable de composer plusieurs solutions métier. Ne pas reconstruire un
logiciel différent pour chaque secteur.

---

# PARTIE 2 — MODÈLE COMMERCIAL ET ORGANISATION DES INSTALLATIONS

## 2.1. REFONTIQ est l'éditeur
REFONTIQ assure prospection, présentation, analyse des besoins, contractualisation,
configuration initiale, installation, personnalisation, formation, maintenance, support,
évolutions. Pas de création libre de comptes entreprise par le public : les entreprises
clientes sont intégrées après une démarche commerciale et contractuelle REFONTIQ.

## 2.2. Une installation indépendante par entreprise
Chaque installation possède ses propres bases de données, utilisateurs, sessions, documents,
fichiers, paramètres, modules activés, workflows, identités visuelles, configurations,
journaux, données métier, sauvegardes. Les données d'une entreprise ne doivent jamais être
accessibles depuis une autre installation. Déployer plusieurs installations du même produit
sans dupliquer le code source.

## 2.3. Gestion de plusieurs sociétés dans une installation
Une installation peut gérer groupe, sociétés, filiales, établissements, agences, sites
opérationnels, directions, départements, services, équipes, employés. Hiérarchie
configurable. Une installation simple peut utiliser une structure réduite sans créer tous
les niveaux.

## 2.4. Gestion des utilisateurs
Chaque utilisateur : identité, compte, identifiant de connexion, statut, rôles, permissions,
périmètre organisationnel, tableau de bord adapté, historique d'activité. Accès limité aux
informations et opérations autorisées. Statuts : actif, suspendu, désactivé, en attente
d'activation.

## 2.5. Modèle de commercialisation
Licence par entreprise. Gérer : client, contrat, licence, dates de début/fin, nombre
d'utilisateurs, modules inclus, extensions souscrites, options de personnalisation,
conditions de maintenance et support, renouvellements, périodes de validité. La gestion
commerciale des licences est distincte des opérations métier. Ne pas imposer d'abonnement
mensuel ni de paiement en ligne ; rester configurable. Prévoir une possibilité future de
gestion centralisée des licences REFONTIQ, sans dépendance permanente à un serveur central
pour le fonctionnement quotidien d'une installation autorisée.

---

# PARTIE 3 — PRINCIPES FONCTIONNELS

## 3.1. Modularité
Chaque module : activable, désactivable, configurable, autorisable par rôle, associable,
extensible. La désactivation ne supprime pas les données. Vérifier les dépendances et
signaler les conséquences avant toute désactivation à conséquences.

## 3.2. Personnalisation
Deux niveaux : **par configuration** (logo, nom, couleurs, favicon, langue, fuseau, devise,
formats, préférences, paramètres métier, champs configurables, workflows, modules activés,
règles d'accès) et **par extension** (champs métier, formulaires, règles, connecteurs,
workflows, rapports, extensions sectorielles, interfaces client). Isoler les personnalisations
du noyau pour faciliter les mises à jour.

## 3.3. Expérience utilisateur
Responsive (ordinateur, tablette, smartphone), professionnelle, claire, rapide, adaptée aux
profils. Éviter écrans surchargés et menus complexes. Tableaux de bord adaptés aux
responsabilités et permissions.

## 3.4. Fonctionnement hors connexion limité
Gérer : données en cache, durée de validité, modifications locales, erreurs de
synchronisation, conflits, tentatives, traçabilité. Les opérations financières définitives,
validations sensibles, changements de droits et contrôles centraux ne sont pas validés hors
connexion. Ne jamais afficher une opération comme définitivement enregistrée sur le serveur
lorsqu'elle est seulement stockée localement.

---

# PARTIE 4 — ARCHITECTURE GÉNÉRALE

## 4.1. Monolithe modulaire
Application cohérente, domaines métier clairement séparés. Pas de microservices complexes
sans justification. Évolution future vers des services séparés si justifié.

## 4.2. Backend principal : Rust
Stack de référence : Rust, Cargo, Tokio (async), Axum (HTTP), SQLx (PostgreSQL), Serde,
Tracing, OpenAPI, bibliothèques d'authentification/validation/sécurité. Vérifier
compatibilité, maintenance, sécurité et pertinence avant de figer les dépendances. Ne pas
multiplier inutilement les bibliothèques.

## 4.3. Frontend
TypeScript, React, HTML5, CSS3, système de composants cohérent, système de formulaires,
bibliothèque de tableaux et graphiques si nécessaire, gestion d'état adaptée à la complexité
réelle. Le framework de construction frontend est choisi après audit et documenté. Ne pas
installer de solutions concurrentes pour un même besoin.

## 4.4. Base de données : PostgreSQL
Modèle relationnel documenté, contraintes d'intégrité, clés étrangères, index adaptés,
transactions, migrations, sauvegardes, restauration testée, journalisation des opérations
importantes, contrôle des accès, gestion des suppressions et archivages. SQLx avec requêtes
sûres et migrations versionnées. Pas de SQL par concaténation de chaînes.

## 4.5. Stockage des documents
Couche d'abstraction, compatible local / S3 / cloud. Pas de dépendance à un fournisseur
unique. Intégrer : contrôle d'accès, types de fichiers, limites de taille, contrôle des noms,
vérification extensions/contenus, protection contre les fichiers malveillants, métadonnées,
versions, archivage, suppression contrôlée, journalisation des accès sensibles.

## 4.6. Communication
API REST versionnée (ex. `/api/v1/`), JSON, OpenAPI, authentification sécurisée,
autorisations par endpoint, pagination, filtres, tri, gestion cohérente des erreurs,
limitation de débit, webhooks signés, connecteurs externes.

## 4.7. Architecture logique
Domaines métier indépendants (indicatif) : Identity, AccessControl, Organization,
Dashboard, Documents, Notifications, Audit, HumanResources, Finance, CRM, Inventory,
Procurement, Projects, ITSupport, Assets, Communication, SectorModules, Integrations,
Licensing. Convention homogène. Chaque domaine sépare : modèles, règles métier, cas
d'utilisation, accès aux données, API, permissions, tests. Le frontend suit une
organisation par domaines fonctionnels.

---

# PARTIE 5 — PRÉPARATION OBLIGATOIRE DE L'ENVIRONNEMENT

## 5.1. Règle absolue
Ne pas commencer le développement fonctionnel avant d'avoir audité et préparé
l'environnement. Phase obligatoire. Déterminer ce qui existe, ce qui fonctionne et ce qui
manque. Ne pas réinstaller un outil déjà opérationnel.

## 5.2. Dossier du projet
Répertoire de travail `G:\Projets`. Créer `G:\Projets\REFONTIQ-ENTERPRISE`. S'il existe,
l'inspecter avant modification. Ne jamais écraser un projet ou des fichiers existants.

## 5.3. Audit de l'environnement
Vérifier : OS, Git, Rust, rustup, Cargo, toolchain Rust, composants Rust, Node.js, npm,
PostgreSQL, client PostgreSQL, Docker, Docker Compose, éditeur, outils de test, navigateurs
de test, formatage/lint, disponibilité des ports, espace disque, variables
d'environnement. Documenter versions et état. Ne pas confondre installé et fonctionnel.

## 5.4. Installation des composants manquants
Installer uniquement les composants nécessaires absents ou défectueux. Vérifier la
compatibilité. Pas de mise à jour globale risquée sans nécessité. Ne pas remplacer une
installation existante qui fonctionne sans justification. Ne pas exposer de secrets dans
les fichiers suivis par Git.

## 5.5. Configuration locale
Variables d'environnement locales, `.env.example`, configuration backend/frontend,
connexion PostgreSQL, configuration stockage, journaux, tests, Docker, scripts de
démarrage/vérification/migration. Les secrets réels restent dans des fichiers locaux ignorés
par Git ou dans un gestionnaire de secrets.

## 5.6. Vérifications obligatoires avant développement
1. Rust et Cargo fonctionnent. 2. Le backend minimal compile. 3. Le serveur backend
démarre. 4. Une route de santé répond. 5. PostgreSQL démarre et accepte une connexion.
6. Le backend communique avec PostgreSQL. 7. Une migration initiale s'applique sur une
base de test. 8. Le frontend s'installe et démarre. 9. Le frontend appelle le backend.
10. Les variables d'environnement sont lues. 11. Docker construit les images. 12. Docker
Compose démarre les services locaux. 13. Les tests automatiques de base passent. 14. Git
fonctionne. 15. Les fichiers sensibles sont exclus du dépôt.
Aucun développement fonctionnel tant que les fondations ne sont pas vérifiées.

## 5.7. Documentation de préparation
Au minimum : `README.md`, `docs/ENVIRONMENT_SETUP.md`, `docs/ARCHITECTURE.md`,
`docs/TECH_STACK.md`, `docs/DEVELOPMENT_GUIDE.md`, `.env.example`, `.gitignore`. Documenter
les commandes exactes pour installer, lancer, tester et arrêter le projet.

---

# PARTIE 6 — ORGANISATION DES AGENTS

## 6.1. Agent principal : chef d'orchestre
Responsabilité globale : définir les tâches, découper le travail, distribuer les missions,
contrôler les résultats, arbitrer les choix techniques, prévenir les conflits, vérifier les
intégrations, maintenir la documentation, valider chaque phase. Ne jamais déléguer la
responsabilité finale de la cohérence du produit.

## 6.2. Agents spécialisés (selon disponibilité)
- **Architecture et backend Rust** : architecture, domaines, API, règles métier, sécurité,
  PostgreSQL, transactions, tests.
- **Frontend** : React, TypeScript, composants, navigation, formulaires, tableaux,
  graphiques, responsive, API.
- **Base de données** : modèle, relations, index, contraintes, migrations, intégrité,
  performances, sauvegarde.
- **UX/UI et design** : analyse de la référence visuelle, inventaire des composants,
  système de design, cohérence, responsive. Ne pas inventer une identité visuelle à la
  place de la référence officielle.
- **Sécurité** : risques, permissions, authentification, sessions, protection API/fichiers,
  audit, vulnérabilités.
- **Tests et qualité** : unitaires, intégration, fonctionnels, permissions, non-régression,
  performance, critères d'acceptation.
- **Documentation** : technique, utilisateur, installation, administration, maintenance,
  sauvegarde/restauration.
- **Métier sectoriels** : finance, RH, scolarité, hôtellerie, santé, sécurité, logistique,
  BTP, juridique, formation. Documenter règles métier, cas d'usage, points réglementaires à
  faire valider.

## 6.3. Règles de coordination
Consulter les conventions avant de modifier un domaine partagé. Pas de modifications
simultanées non coordonnées de fichiers sensibles. Chaque mission précise : objectif,
périmètre, fichiers/domaines, dépendances, contraintes, résultat attendu, tests,
documentation. Une tâche est terminée après vérification, tests et documentation — pas
lorsque le code est seulement écrit.

---

# PARTIE 7 — SOCLE FONCTIONNEL OBLIGATOIRE

## MODULE 1 — ADMINISTRATION GÉNÉRALE
Configuration de l'installation ; informations entreprise ; groupes/sociétés ; filiales ;
établissements ; agences ; directions ; départements ; services ; équipes ; paramètres
généraux ; devise principale ; fuseau ; langues ; identité visuelle ; gestion des modules ;
workflows ; paramètres sécurité ; paramètres intégrations. Configuration simple (petite
entreprise) et hiérarchique avancée (groupe).

## MODULE 2 — UTILISATEURS, AUTHENTIFICATION ET SÉCURITÉ
Création de comptes par administrateurs autorisés ; invitation ; activation ; désactivation ;
suspension ; réinitialisation sécurisée des mots de passe ; sessions ; déconnexion ;
appareils si nécessaire ; MFA ; politique de mots de passe ; protection des tentatives
répétées ; journalisation des connexions ; rôles ; permissions ; affectation organisationnelle ;
historique. Rôles initiaux configurables : Administrateur principal, Administrateur, Direction
générale, Responsable de département, Responsable de service, Manager, Comptable,
Responsable RH, Employé, Auditeur, Lecteur (modèles de départ, permissions configurables).

## MODULE 3 — TABLEAUX DE BORD
Widgets configurables ; indicateurs clés ; graphiques ; statistiques ; activités récentes ;
tâches en attente ; notifications ; alertes ; raccourcis ; filtres par période et
organisationnels ; personnalisation autorisée. Exemples : Direction (CA, dépenses,
trésorerie, performance, alertes), Comptabilité (factures, paiements, échéances,
rapprochements, opérations en attente), RH (effectifs, absences, congés, recrutements),
Stock (niveaux, mouvements, alertes, commandes). Un utilisateur ne voit jamais des
indicateurs calculés à partir de données auxquelles il n'a pas accès.

## MODULE 4 — DOCUMENTS ET FICHIERS
Téléversement ; téléchargement ; classement ; catégories ; dossiers ; métadonnées ;
recherche ; filtres ; prévisualisation sécurisée ; versions ; partage contrôlé ; droits
d'accès ; archivage ; historique ; suppression contrôlée. Espaces documentaires liés aux
employés, clients, fournisseurs, projets, factures, contrats et dossiers métier. Documents
sensibles protégés par permissions spécifiques.

## MODULE 5 — NOTIFICATIONS ET WORKFLOWS
Notifications : application, email, webhook, alertes métier, rappels, échéances, validations,
erreurs. Workflows : demande, soumission, validation, refus, demande de correction,
escalade, clôture, historique des décisions. Circuits de validation configurables selon type
d'opération, montants, département, hiérarchie. Workflows traçables.

## MODULE 6 — JOURNAL D'ACTIVITÉ ET RAPPORTS
Journal connexions ; modifications ; validations ; historique des opérations ; accès
sensibles ; changements de permissions ; recherche ; filtres ; export autorisé ; rapports
périodiques. Les événements enregistrent acteur, date, action, ressource, résultat. Les
journaux d'audit ne sont pas modifiables par les utilisateurs ordinaires.

---

# PARTIE 8 — MODULES MÉTIER GÉNÉRAUX

## MODULE 7 — RESSOURCES HUMAINES
Dossiers employés ; informations professionnelles ; coordonnées de gestion ; affectations ;
départements ; services ; postes ; responsables hiérarchiques ; statuts ; historique
professionnel ; contrats/avenants/documents/périodes d'essai/renouvellements/départs/
archivage ; présences/absences/retards/congés/autorisations/plannings/horaires/heures
supplémentaires ; recrutement/candidatures/entretiens/formations/compétences/évaluations/
objectifs/suivi des performances ; équipements attribués ; procédure de départ (restitution,
désactivation, archivage). Protéger strictement données personnelles et informations RH.

## MODULE 8 — FINANCE ET COMPTABILITÉ
Gestion : recettes, dépenses, trésorerie, caisses, banques, comptes, budgets, centres de
coûts, factures clients/fournisseurs, paiements, échéances, créances, dettes, règlements,
justificatifs, immobilisations, amortissements, rapports financiers. Comptabilité : plan
comptable, journaux, écritures, grand livre, balance, lettrage, clôtures, exercices, états
financiers, export. **Référence OHADA** (SYSCOHADA révisé) : plan comptable OHADA, journaux
comptables, écritures équilibrées, exercices, périodes, immobilisations, amortissements,
états requis, historique des corrections, traçabilité des clôtures. Paramètres fiscaux et
comptables adaptables selon pays. Les règles officielles sont validées par un professionnel
compétent — ne pas inventer de règles comptables ou fiscales. Sécurité comptable : pas de
modification silencieuse d'écriture validée, traçabilité des corrections, annulations,
contrepassations, séparation des responsabilités, validation selon permissions, journalisation,
contrôle des périodes clôturées, prévention des doublons. Multi-devises avec historique des
taux et de leur source/date.

## MODULE 9 — CRM ET GESTION COMMERCIALE
Prospects (création, qualification, source, responsable, historique, relances, conversion) ;
clients (fiche, contacts, coordonnées, historique, documents, contrats, conditions) ; ventes
(opportunités, pipeline, devis, commandes, livraisons, factures, paiements, réclamations,
retours) ; commercial (produits, services, tarifs, remises, conditions de paiement,
commissions). Rapports de performance commerciale.

## MODULE 10 — STOCKS ET INVENTAIRE
Articles ; catégories ; références ; unités ; entrepôts ; emplacements ; entrées ; sorties ;
transferts ; ajustements ; inventaires ; seuils d'alerte ; lots ; numéros de série ;
historique des mouvements ; valorisation ; pertes ; casse ; retours. Multi-dépôts et
établissements. Valorisation configurable selon méthodes autorisées et règles comptables.

## MODULE 11 — ACHATS ET FOURNISSEURS
Fiches fournisseurs ; contacts ; demandes d'achat ; appels d'offres ; comparaison de devis ;
demandes de validation ; bons de commande ; réceptions ; factures fournisseurs ; paiements ;
retours ; litiges ; évaluation des fournisseurs. Intégrations obligatoires : Finance,
Stocks, Documents, Workflows, Budgets. Validation par montant ou département.

## MODULE 12 — PROJETS ET TÂCHES
Projets ; objectifs ; responsables ; membres ; tâches ; sous-tâches ; priorités ; statuts ;
dates ; dépendances ; jalons ; documents ; commentaires ; temps passé ; budgets ; dépenses ;
rapports. Vues : liste, tableau de suivi, calendrier, chronologie.

## MODULE 13 — IT ET SUPPORT TECHNIQUE
Tickets ; incidents ; demandes de service ; catégories ; priorités ; affectation ;
responsables ; statuts ; commentaires ; pièces jointes ; historique ; SLA ; escalade ;
résolution ; satisfaction. Parc informatique : ordinateurs, imprimantes, réseaux, logiciels,
licences, équipements, affectations, garanties, maintenance. Lien avec achats, stocks,
immobilisations et employés.

## MODULE 14 — PARC ET MAINTENANCE
Équipements : véhicules, machines, matériels, équipements techniques, identifiants, état,
localisation, affectation, propriétaire, responsable. Maintenance : préventive, corrective,
périodique, historique, interventions, pièces, coûts, prestataires, échéances, alertes.
Immobilisations et équipements non immobilisés selon règles de l'entreprise.

## MODULE 15 — COMMUNICATION INTERNE
Annonces ; notes internes ; informations de service ; publications ; commentaires ;
documents associés ; notifications ; accusés de lecture ; diffusion par groupe/département ;
archivage. Visibilité contrôlée par permissions et périmètre organisationnel.

---

# PARTIE 9 — EXTENSIONS SECTORIELLES

Neuf extensions faisant partie du périmètre, avec de véritables entités métier, règles de
gestion, formulaires, workflows, rapports et tests (pas de simples menus ou pages de
démonstration).

## MODULE 16 — GESTION DES FORMATIONS
Catalogue ; programmes ; sessions ; modules pédagogiques ; formateurs ; participants ;
inscriptions ; présences ; supports ; évaluations ; résultats ; attestations ; certificats ;
suivi des compétences ; rapports. Formations internes et externes. Intégrations : RH,
finance, documents, notifications.

## MODULE 17 — GESTION DE FLOTTE
Véhicules ; immatriculations ; conducteurs ; affectations ; missions ; trajets ;
kilométrage ; carburant ; entretiens ; assurances ; visites techniques ; pannes ; accidents ;
dépenses ; documents ; alertes d'échéance. Coûts par véhicule et rapports de consommation.
Intégrations : RH, finance, achats, parc, maintenance.

## MODULE 18 — GESTION DE CHANTIER
Chantiers ; clients ; sites ; contrats ; responsables ; équipes ; planning ; tâches ;
avancement ; jalons ; matériaux ; stocks ; engins ; sous-traitants ; main-d'œuvre ; dépenses ;
situations de travaux ; documents ; rapports journaliers ; incidents ; réception ; clôture.
Suivi budgétaire et opérationnel par chantier. Intégrations : projets, achats, stocks,
finance, flotte, RH.

## MODULE 19 — GESTION LOGISTIQUE
Expéditions ; réceptions ; transporteurs ; transitaires ; commandes logistiques ; suivi des
colis ; traçabilité ; entrepôts ; préparation ; livraison ; retours ; coûts de transport ;
frais annexes ; documents de transport ; litiges ; alertes. Transport national et
international. Intégrations : achats, stocks, CRM, finance, flotte.

## MODULE 20 — GESTION SCOLAIRE
Établissements ; années scolaires ; périodes ; classes ; niveaux ; filières ; matières ;
élèves ; responsables légaux ; enseignants ; inscriptions ; réinscriptions ; affectations ;
emplois du temps ; présences ; absences ; notes ; évaluations ; bulletins ; décisions ;
frais scolaires ; paiements ; documents ; communication avec les responsables. Multi-
établissements et années. Protéger particulièrement les données des mineurs.

## MODULE 21 — GESTION HÔTELIÈRE
Établissements ; chambres ; types de chambres ; disponibilités ; réservations ; clients ;
arrivées ; départs ; check-in ; check-out ; tarifs ; saisons ; paiements ; factures ;
services ; restauration si activée ; ménage ; maintenance ; réclamations ; rapports
d'occupation. Annulations et modifications de réservation. Intégrations : CRM, finance,
stocks, RH, documents.

## MODULE 22 — GESTION MÉDICALE
Pour structures médicales autorisées. Établissements ; services ; praticiens ; patients ;
rendez-vous ; admissions ; dossiers médicaux ; consultations ; prescriptions ; examens ;
résultats ; documents ; facturation ; paiements ; historique des soins ; lits si nécessaire ;
stocks médicaux si activée. Informations médicales particulièrement sensibles : permissions
très granulaires, cloisonnement des dossiers, journalisation des consultations/modifications,
protection des documents, consentements selon le cadre applicable, règles de conservation,
contrôles d'accès renforcés. Règles médicales/professionnelles/réglementaires validées par
des personnes compétantes avant toute exploitation réelle. Le module ne doit pas inventer de
diagnostic ni remplacer les décisions des professionnels de santé.

## MODULE 23 — GESTION DE SÉCURITÉ
Entreprises de sécurité privée et organisations de surveillance. Clients ; contrats ; sites
surveillés ; postes ; agents ; affectations ; plannings ; relèves ; présences ; consignes ;
missions ; rondes ; rapports ; incidents ; événements ; main courante ; matériels ; radios ;
équipements ; contrôles ; alertes ; rapports clients. Historiques horodatés et traçabilité
des événements. Données sensibles liées aux sites/opérations avec permissions spécifiques.

## MODULE 24 — GESTION JURIDIQUE
Dossiers ; clients ; parties ; contrats ; documents ; échéances ; audiences ; procédures ;
affaires ; responsables ; honoraires ; facturation ; paiements ; correspondances ;
historique ; alertes ; archivage. Espaces confidentiels et règles d'accès par dossier. Le
logiciel n'est pas un substitut à l'avis d'un professionnel du droit.

---

# PARTIE 10 — INTÉGRATION ENTRE LES MODULES

Exigence fondamentale : les modules ne fonctionnent pas comme des applications
indépendantes. Les opérations traversent plusieurs domaines en conservant leurs
responsabilités métier.

Exemples de flux :
- **Achat de matériel informatique** : demande → validation → contrôle budget → consultation
  fournisseurs → commande → réception → stock → parc → attribution → facture finance →
  paiement → archivage → journalisation.
- **Recrutement et formation** : besoin RH → validation → publication → candidatures →
  sélection → dossier employé → affectation → compétences → formations → évaluation →
  suivi.
- **Vente et livraison** : prospect → client → devis → validation → commande → stock →
  préparation → livraison → facturation → paiement → indicateurs.
- **Chantier** : création → budget → équipes → planification → achats → approvisionnement →
  sorties stock → engins → dépenses → avancement → réception → clôture.

Règles d'intégration : pas de duplication inutile d'objet métier ; identifiants cohérents ;
événements traçables ; opérations financières transactionnelles ; erreurs détectables ;
traitements répétables idempotents ; frontières de responsabilité respectées ; opération
annulable/compensable selon règles métier explicites. Documenter les flux et dépendances
entre modules.

---

# PARTIE 11 — IDENTITÉ VISUELLE ET DESIGN

## 11.1. Référence visuelle officielle
Le propriétaire fournira une image/capture de référence. Elle est la référence visuelle
officielle du produit (pas une simple inspiration) — objectif : reproduction fidèle.
**Consigne obligatoire : ne pas finaliser ni inventer les interfaces principales avant
réception et analyse de cette référence.** On peut préparer les fondations frontend et les
composants neutres, mais pas imposer d'identité visuelle définitive avant étude de l'image.

## 11.2. Analyse de la référence
Dès réception : structure générale, composition, navigation, barre latérale, en-tête,
organisation des zones, couleurs, arrière-plans, typographie, tailles, graisses,
espacements, marges, alignements, proportions, cartes, tableaux, boutons, champs,
formulaires, icônes, bordures, ombres, rayons, États visuels, hiérarchie. Documenter le
système de design.

## 11.3. Fidélité
Respecter proportions, hiérarchie visuelle et éléments de la référence. Ne pas remplacer
arbitrairement navigation, palette, disposition ou composants par des éléments
visuellement incompatibles. Si un élément n'apparaît pas dans la capture, ne pas prétendre
connaître son apparence exacte — documenter et proposer une extension cohérente.

## 11.4. Vérification visuelle
Comparer captures à la référence, vérifier dimensions/proportions, espacements, couleurs,
typographie, composants, corriger les écarts, tester les résolutions. Fidélité vérifiée,
pas seulement déclarée.

## 11.5. Responsive
Adapter mobile/tablette sans dénatuer l'identité visuelle (hiérarchie, lisibilité, actions
essentielles, navigation, cohérence des composants).

## 11.6. Identité de chaque client
Personnalisation par installation : nom, logo, couleurs, favicon, identité de connexion,
éléments de marque, coordonnées, préférences. REFONTIQ reste identifiable comme éditeur.
Possibilité de marque blanche future.

---

# PARTIE 12 — LANGUES ET INTERNATIONALISATION
Première version : français et anglais, extensible à d'autres langues. Toutes les chaînes
d'interface externalisées dans un système de traduction — ne pas coder en dur les textes
dans les composants. Prévoir : traductions, formats de date, formats numériques, devises,
fuseaux, pluralisation, formats d'adresse, formats de téléphone, formats de documents.
Langue définie au niveau de l'installation et, si pertinent, de l'utilisateur.

---

# PARTIE 13 — RÈGLES FINANCIÈRES ET MULTIDEVISES
Devise principale par installation ; devises secondaires ; taux de conversion ; dates de taux ;
historiques ; montants précis ; règles d'arrondi documentées ; rapports par devise ;
opérations multidevises. **Jamais de nombres flottants binaires ordinaires pour les montants
financiers** — types décimaux adaptés et stratégie cohérente de précision et d'arrondi.
Les règles OHADA sont la première référence comptable ; les paramètres fiscaux et
réglementaires restent configurables selon le pays.

---

# PARTIE 14 — SÉCURITÉ ET PROTECTION DES DONNÉES
Sécurité intégrée dès la conception.

**14.1 Authentification** : stockage sécurisé des mots de passe (algorithme adapté), sessions
protégées, expiration, révocation, protection des tentatives répétées, MFA, réinitialisation
sécurisée, vérification des accès. Ne jamais stocker un mot de passe en clair.

**14.2 Autorisations** : contrôle combinant rôles, permissions, ressources, actions,
périmètres organisationnels, attributs contextuels. Vérifications côté backend. Masquer un
bouton dans le frontend n'est jamais une protection suffisante.

**14.3 Protection des données** : HTTPS en production, protection des secrets, chiffrement
adapté des données sensibles, contrôle des accès aux fichiers, anti-injection, anti-
attaques web courantes, validation des entrées, contrôle des uploads, limitation de débit,
protection contre accès non autorisés, journaux de sécurité, sauvegardes protégées.

**14.4 Données sensibles** : renforcé pour RH, médicales, juridiques, financières,
scolaires, opérationnelles de sécurité. Politiques d'accès et de conservation adaptées.

**14.5 Audit** : événements importants traçables (utilisateur, date/heure, action, ressource,
résultat, contexte, origine technique si justifiée). Ne pas enregistrer inutilement les
secrets ou données sensibles en clair dans les journaux.

**14.6 Analyse de sécurité** : contrôles réguliers (dépendances, vulnérabilités,
permissions, API, authentification, sessions, uploads, données, configuration, secrets,
exposition réseau). Risques classés par gravité, corrigés avant livraison.

---

# PARTIE 15 — API ET INTÉGRATIONS EXTERNES
API REST documentée, OpenAPI, authentification des intégrations, permissions spécifiques,
webhooks, signature des webhooks, gestion des erreurs, journalisation, révocation des accès,
limitation de débit, versionnement. Architecture de connecteurs (email, paiement, banques si
API autorisées, stockage, communication, signature électronique, comptabilité, transport,
pointage, outils métier). Pas de dépendance obligatoire à un fournisseur unique. Ne pas
inventer de disponibilité d'API ou de compatibilité non vérifiée.

---

# PARTIE 16 — MODE HORS CONNEXION ET SYNCHRONISATION
Distinction : données synchronisées, données locales, brouillons, opérations en attente,
confirmées, en erreur. À la reconnexion : détecter les éléments en attente, vérifier leur
validité et permissions, envoyer les autorisées, détecter les conflits, appliquer une
stratégie de résolution explicite, présenter les conflits nécessitant une décision humaine,
conserver l'historique de synchronisation. Les opérations financières définitives,
validations sensibles et changements de permissions ne sont pas validés hors connexion.

---

# PARTIE 17 — HÉBERGEMENT ET DÉPLOIEMENT
Flexibilité : **Option A** cloud dédié ; **Option B** infrastructure du client ; **Option C**
infrastructure gérée par REFONTIQ. Déploiement sans dépendre d'une seule plateforme. Docker et
Docker Compose. Documenter exigences serveur, ports, ressources, variables, procédures.

**17.1 Environnements** : développement, tests, préproduction, production. Pas de données de
production en tests sans protection et anonymisation.

**17.2 Sauvegardes** : automatiques, fréquence configurable, rétention configurable,
stockage sécurisé, contrôle de réussite, journalisation, restauration, tests de
restauration. Une sauvegarde jamais restaurée et vérifiée n'est pas une stratégie de reprise
validée.

**17.3 Mises à jour** : versionnement, notes de version, migrations, contrôles
préalables, sauvegarde avant, vérification après, retour arrière si possible. Les
personnalisations d'un client ne sont pas écrasées par une mise à jour du noyau.

---

# PARTIE 18 — QUALITÉ, TESTS ET PERFORMANCE
**18.1 Tests obligatoires** : unitaires, intégration, API, frontend, end-to-end, permissions,
sécurité, migration, sauvegarde/restauration, synchronisation hors connexion, non-
régression.

**18.2 Scénarios transversaux** : création organisation, création utilisateurs, attribution
rôles, restriction des accès, création achat, validation, réception, entrée stock,
facturation, paiement, rapports, archivage, désactivation utilisateur, changement de
permissions, tentative d'accès non autorisé.

**18.3 Performance** : pagination serveur, indexation, requêtes optimisées, chargement
progressif, cache maîtré, asynchrone si pertinent, surveillance des temps de réponse,
gestion des erreurs. Pas d'optimisation prématurée au détriment de la lisibilité.
Objectifs de performance mesurables après définition des scénarios et du matériel cible.

**18.4 Qualité du code** : typage, conventions, formatage, lint, gestion des erreurs,
documentation, tests, absence de secrets, absence de duplication injustifiée, architecture
cohérente. Maintenable par une autre équipe technique.

---

# PARTIE 19 — DOCUMENTATION À PRODUIRE
Documentation générale (présentation, objectifs, architecture, stack, conventions,
organisation, dépendances) ; technique (installation, configuration, démarrage/arrêt, tests,
API, base, migrations, stockage, sécurité, logs, déploiement, sauvegarde, restauration,
mise à jour) ; fonctionnelle par module (objectif, utilisateurs, permissions, entités,
écrans, workflows, règles métier, dépendances, rapports, tests) ; utilisateur (guides
adaptés : administrateur, direction, RH, comptabilité, achats, commercial, employé,
responsables sectoriels). Ne pas attendre la fin du projet.

---

# PARTIE 20 — STRUCTURE INDICATIVE DU PROJET
Structure indicative : `backend/` (Cargo.toml, Cargo.lock, migrations/, src/
{main.rs, config/, shared/, infrastructure/, modules/{identity, organization, access_control,
dashboard, documents, notifications, audit, hr, finance, crm, inventory, procurement,
projects, it_support, assets, sector_modules}, api/}, tests/) ; `frontend/` (package.json,
src/ {app/, components/, layouts/, modules/, services/, hooks/, i18n/, styles/, types/},
tests/) ; `docs/` (ARCHITECTURE, ENVIRONMENT_SETUP, TECH_STACK, DEVELOPMENT_GUIDE, SECURITY,
DATABASE, API, MODULES, DESIGN_SYSTEM, TESTING, DEPLOYMENT, USER_GUIDES/) ; `infrastructure/`
(docker/, scripts/, deployment/) ; `.env.example` ; `.gitignore` ; `docker-compose.yml` ;
`README.md`. Structure à justifier après audit — ne pas la reproduire aveuglément.

---

# PARTIE 21 — PLAN DE RÉALISATION

Le projet est réalisé progressivement, avec des critères de validation précis.

**PHASE 0 — Prise de connaissance et audit**
Objectifs : lire le cahier des charges, identifier les contraintes, examiner
l'environnement et le dossier cible, identifier les outils disponibles, vérifier les
versions, identifier les risques, préparer le plan de travail. Livrables : rapport
d'audit, inventaire des outils, liste des composants manquants, plan d'installation,
proposition d'architecture initiale, liste des risques et dépendances. Critère de
validation : aucune installation ni modification importante avant l'audit.

**PHASE 1 — Préparation de l'environnement**
Objectifs : créer/vérifier le dossier, installer les composants manquants, préparer
Rust, le frontend, PostgreSQL, Docker, les variables, les scripts, initialiser le
dépôt selon autorisation. Livrables : environnement fonctionnel, documentation
d'installation, backend minimal compilable, frontend minimal démarrable, connexion
PostgreSQL vérifiée, Docker vérifié, tests initiaux passants. Critère de validation :
les fondations techniques fonctionnent réellement.

**PHASE 2 — Conception technique détaillée**
Objectifs : architecture finale, modèle de données, frontières des domaines,
stratégie des permissions, des migrations, d'intégration, d'audit, contrats API.
Livrables : diagrammes d'architecture, schéma de données, documentation des domaines,
matrice initiale des permissions, spécification API, plan de tests. Critère de
validation : les décisions structurantes sont documentées avant leur généralisation.

**PHASE 3 — Socle technique et identité**
Objectifs : initialisation de l'application, authentification, gestion des
utilisateurs, rôles, permissions, organisation, paramètres, journal d'audit, gestion
des erreurs, base de l'API. Livrables : backend du socle, frontend du socle, base de
données initiale, tests, documentation. Critère de validation : un administrateur
autorisé peut configurer une installation, créer des utilisateurs et contrôler leurs
accès.

**PHASE 4 — Système de design et interfaces**
Condition : analyse préalable de la référence visuelle fournie par le propriétaire.
Objectifs : formaliser le système de design, composants communs, navigation,
layouts, tableaux de bord, formulaires, tableaux, responsive. Livrables :
documentation du design, bibliothèque de composants, interfaces de référence,
captures de comparaison, vérifications responsive. Critère de validation : les
interfaces respectent la référence visuelle et les parcours essentiels sont
utilisables.

**PHASE 5 — Documents, notifications et workflows**
Objectifs : gestion documentaire, notifications, circuits de validation, historique,
journaux, rapports. Critère de validation : les opérations transversales sont
fonctionnelles et traçables.

**PHASE 6 — Modules métier généraux**
Ordre recommandé : 1. RH ; 2. Finance et comptabilité ; 3. CRM et commercial ;
4. Stocks ; 5. Achats ; 6. Projets et tâches ; 7. IT et support ; 8. Parc et
maintenance ; 9. Communication interne. Ordre ajustable selon les dépendances réelles
(documentées). Critère de validation : chaque module possède ses fonctions
essentielles, ses permissions, ses tests et ses intégrations.

**PHASE 7 — Extensions sectorielles**
Les neuf extensions : 1. Formations ; 2. Flotte ; 3. Chantiers ; 4. Logistique ;
5. Scolaire ; 6. Hôtellerie ; 7. Médical ; 8. Sécurité ; 9. Juridique. Chaque
extension est testée individuellement et avec les modules communs dont elle dépend.
Critère de validation : chaque extension est fonctionnelle, documentée et intégrée
au socle.

**PHASE 8 — Intégrations et automatisations**
Objectifs : connecter les modules, workflows transversaux, événements internes, API
externes prévues, gestion des erreurs et reprises, tests de bout en bout. Critère de
validation : les principaux processus métier traversent plusieurs modules sans
incohérence de données.

**PHASE 9 — Sécurité et robustesse**
Objectifs : audit de sécurité, tests de permissions, vérification des données, tests
de charge ciblés, vérification des sauvegardes, restauration, gestion des erreurs,
tests de non-régression. Critère de validation : aucune vulnérabilité critique ou
élevée non traitée à la livraison.

**PHASE 10 — Préparation de la production**
Objectifs : configuration de production, Docker et déploiement, documentation,
sauvegardes, monitoring, logs, procédures de mise à jour et de restauration, guide
d'installation client. Critère de validation : une installation indépendante peut
être préparée et vérifiée selon une procédure documentée.

**PHASE 11 — Validation et livraison**
Livrables : version stable, documentation complète, tests exécutés, rapport de
sécurité, rapport de qualité, procédure d'installation, procédure de sauvegarde,
procédure de restauration, notes de version, liste des limites connues, guide
administrateur, guide utilisateur. Ne jamais déclarer le produit terminé si des
modules prévus sont seulement des maquettes ou des écrans sans fonctionnement réel.

---

# PARTIE 22 — CRITÈRES GÉNÉRAUX D'ACCEPTATION

Le produit n'est prêt que si les conditions suivantes sont satisfaites :

**Architecture** : backend Rust opérationnel ; frontend TypeScript/React
opérationnel ; PostgreSQL opérationnel ; architecture modulaire documentée ; API
versionnée ; migrations contrôlées.

**Installation** : environnement reproductible ; installation documentée ;
variables correctement configurées ; Docker fonctionnel selon le mode retenu ;
procédure de démarrage vérifiée.

**Organisation** : plusieurs sociétés possibles dans une installation ;
hiérarchie organisationnelle configurable ; plusieurs utilisateurs ; permissions
granulaires ; isolation des installations clientes.

**Modules** : les 15 modules généraux réalisés ; les 9 extensions sectorielles
réalisées ; dépendances documentées ; workflows essentiels fonctionnels ; données
cohérentes entre modules.

**Interface** : design conforme à la référence fournie ; responsive ; français et
anglais ; navigation cohérente ; tableaux de bord adaptés ; formulaires utilisables.

**Sécurité** : authentification sécurisée ; permissions vérifiées côté backend ;
données sensibles protégées ; journalisation ; protection des fichiers ; secrets
non exposés ; tests de sécurité réalisés.

**Fiabilité** : tests automatisés ; gestion des erreurs ; sauvegardes ; restauration
testée ; migrations vérifiées ; non-régression.

**Documentation** : technique, fonctionnelle, d'installation, de déploiement,
guides d'utilisation.

---

# PARTIE 23 — RÈGLES DE TRAVAIL ET AUTORISATIONS

Ces règles sont obligatoires.

**23.1 Audit avant action** : toujours inspecter l'existant avant de créer,
remplacer ou modifier. Ne pas supposer qu'un dossier est vide, qu'un outil est
absent. Ne pas supprimer un fichier parce qu'il semble inutile sans avoir compris
son rôle.

**23.2 Préserver l'existant** : éviter les réécritures globales injustifiées ;
préférer les changements ciblés, documentés et testés ; ne pas supprimer des
fonctionnalités existantes sans justification et autorisation.

**23.3 Autorisation préalable** : les opérations locales de préparation,
d'analyse et de développement s'effectuent dans le périmètre autorisé, mais une
autorisation explicite est requise avant : toute suppression irréversible ; toute
migration destructive ; toute réinitialisation d'une base contenant des données
utiles ; toute modification d'une base ou de secrets/variables de production ; tout
déploiement en production ; toute dépense ou souscription payante ; toute
publication publique engageant REFONTIQ ; toute action ayant un impact sur un
client réel ; toute opération exposant des données sensibles. Ne jamais prétendre
qu'une opération a été réalisée si elle n'a pas été exécutée et vérifiée.

**23.4 Gestion des décisions** : documenter pour chaque décision technique
importante : le problème, les options étudiées, le choix retenu, la
justification, les conséquences, les risques, les alternatives écartées. Ne pas
demander validation pour chaque détail technique ordinaire, mais ne pas prendre
seul une décision changeant fondamentalement le modèle commercial, la sécurité,
les données ou l'architecture sans justification et validation appropriée.

**23.5 Transparence** : à chaque étape importante, produire un rapport court et
précis : ce qui a été inspecté, réalisé, testé, les résultats, les erreurs, les
risques, les éléments bloquants, la prochaine étape. Ne pas masquer un échec de
test ni présenter une fonctionnalité partiellement terminée comme complète.

---

# PARTIE 24 — GESTION DES RISQUES ET DES POINTS À VALIDER

**24.1 Comptabilité et fiscalité** : SYSCOHADA révisé comme première base de
conception ; règles fiscales, obligations déclaratives et états réglementaires à
valider par des professionnels compétents dans chaque juridiction concernée.

**24.2 Santé** : règles de confidentialité, conservation, consentement et accès
aux dossiers à valider avant toute exploitation réelle.

**24.3 Éducation** : données des mineurs avec protections renforcées.

**24.4 Droit** : règles de confidentialité et conservation des dossiers à valider
par les professionnels concernés.

**24.5 Sécurité privée** : fonctions de gestion opérationnelle respectant les
obligations et limites réglementaires applicables.

**24.6 Personnalisations client** : conçues pour ne pas casser le noyau commun ni
empêcher les mises à jour.

**24.7 Montée en charge** : pas de supposition de fonctionnement à grande
échelle sans mesure ; objectifs de capacité définis, mesurés et documentés.

---

# PARTIE 25 — LIVRABLES ATTENDUS À LA FIN

1. Code source complet. 2. Backend Rust. 3. Frontend TypeScript/React. 4.
Migrations PostgreSQL. 5. Modules généraux. 6. Neuf extensions sectorielles.
7. API documentées. 8. Systèmes de permissions. 9. Workflows. 10. Système
documentaire. 11. Notifications. 12. Journaux d'audit. 13. Tests automatisés.
14. Fichiers Docker. 15. Scripts d'installation. 16. Scripts de démarrage.
17. Scripts de test. 18. Configurations d'exemple. 19. Documentation
technique. 20. Documentation fonctionnelle. 21. Guides administrateur.
22. Guides utilisateur. 23. Procédures de sauvegarde. 24. Procédures de
restauration. 25. Procédures de mise à jour. 26. Rapports de sécurité.
27. Rapports de tests. 28. Notes de version. 29. Procédure reproductible
d'installation indépendante pour un client. 30. Rapport final de conformité au
cahier des charges.

---

# PARTIE 26 — PREMIÈRE MISSION À EXÉCUTER

Ordre à respecter :

**Étape 1** : lire intégralement le cahier des charges. Ne pas commencer par coder.

**Étape 2** : analyser l'environnement (système, outils, versions, dépendances,
dossier `G:\Projets`).

**Étape 3** : examiner le dossier cible. Créer ou vérifier
`G:\Projets\REFONTIQ-ENTERPRISE` sans écraser un contenu existant.

**Étape 4** : établir un rapport d'audit (composants présents, absents,
fonctionnels ou nécessitant correction).

**Étape 5** : proposer le plan de préparation (installations nécessaires,
versions compatibles, vérifications).

**Étape 6** : préparer l'environnement (uniquement les éléments manquants ou
défectueux, dans le périmètre autorisé).

**Étape 7** : vérifier les fondations techniques (Rust, Cargo, PostgreSQL,
frontend, Docker, API, migrations, tests minimaux).

**Étape 8** : organiser les agents (missions, responsabilités, conventions
communes).

**Étape 9** : produire la conception technique détaillée (domaines, modèle de
données, API, permissions, dépendances).

**Étape 10** : attendre la référence visuelle avant de figer les interfaces.
Dès réception de l'image de design, l'analyser et l'intégrer au système de
design.

**Étape 11** : commencer la réalisation par le socle, en respectant le plan de
phases et les critères d'acceptation.

---

# INSTRUCTION FINALE AU CHEF D'ORCHESTRE

Traiter ce document comme la spécification de référence du projet REFONTIQ
Enterprise Management Platform.

- Ne pas réduire le projet à un simple tableau de bord CRUD.
- Ne pas réaliser uniquement des interfaces visuelles.
- Ne pas créer de modules fictifs dont les boutons ne fonctionnent pas.
- Ne pas développer chaque secteur comme une application séparée.
- Ne pas mélanger les données des installations clientes.
- Ne jamais contourner les permissions.
- Ne pas sacrifier la sécurité, la cohérence des données ou la
maintenabilité pour aller plus vite.

Construire une véritable plateforme de gestion d'entreprise, professionnelle,
modulaire, extensible et exploitable. Travailler par étapes, avec des résultats
vérifiables et une documentation maintenue à jour.

Si une exigence est techniquement ambiguë : l'analyser, proposer une solution
et documenter le choix. Si une exigence est réglementairement incertaine : la
signaler et demander une validation compétente, au lieu d'inventer une règle.
Si une décision nécessite l'autorisation du propriétaire : s'arrêter avant
l'action concernée.

**Critère final de réussite : REFONTIQ doit disposer d'un produit logiciel
solide, réutilisable et commercialisable, pouvant être installé
indépendamment chez différentes entreprises, adapté à leurs organisations et à
leurs secteurs, sans reconstruire l'ensemble du logiciel pour chaque nouveau
client.**

Commencer par la PHASE 0 : audit complet et rapport de préparation. Ne pas
commencer par le développement des modules métier.
