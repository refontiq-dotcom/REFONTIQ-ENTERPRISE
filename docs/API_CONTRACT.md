# API_CONTRACT.md (draft) — REFONTIQ Enterprise

## Schéma OpenAPI 3.0 — Endpoints socle

Les spécifications ci-dessous constituent le **contrat d'interface de base** (PHASE 2). Elles seront complétées et validées lors de l'implémentation en PHASE 3.

---

## 1. Endpoint `/api/v1/health`

**Route existante** — vérifie la santé de l'application.

```http
GET /api/v1/health HTTP/1.1
Host: api.example.com
Accept: application/json
```

### Réponse 200 (OK)

```json
{
  "service": "refontiq-enterprise",
  "status": "ok",
  "database": "ok",
  "version": "0.1.0"
}
```

### Réponse 503 (Degraded)

```json
{
  "service": "refontiq-enterprise",
  "status": "degraded",
  "database": "error",
  "version": "0.1.0"
}
```

---

## 2. Endpoint `/api/v1/auth/login`

**Authentification principale**.

```http
POST /api/v1/auth/login HTTP/1.1
Host: api.example.com
Content-Type: application/json
```

### Corps de la requête

| Champ | Type | Description |
|-------|------|-------------|
| `email` | string | Adresse e-mail de l'utilisateur |
| `password` | string | Mot de passe (en clair, jamais stocké) |
| `remember_me` | boolean | Si true, durée de session prolongée |

### Réponse 200 (Success)

```json
{
  "access_token": "token_string",
  "refresh_token": "token_string",
  "expires_in": 3600,
  "token_type": "Bearer",
  "user": {
    "id": "uuid",
    "email": "string",
    "name": "string",
    "role": "string",
    "organization_id": "uuid"
  }
}
```

### Réponses d'erreur

| Code | Description |
|------|-------------|
| 401 | `invalid_credentials` — Email ou mot de passe invalide |
| 423 | `account_locked` — Compte suspendu ou désactivé |

---

## 3. Endpoint `/api/v1/auth/logout`

```http
POST /api/v1/auth/logout HTTP/1.1
Authorization: Bearer <token>
```

### Réponse 200

```json
{
  "message": "Session révokée avec succès"
}
```

---

## 4. Endpoint `/api/v1/auth/refresh`

```http
POST /api/v1/auth/refresh HTTP/1.1
Content-Type: application/json
```

### Corps de la requête

```json
{
  "refresh_token": "token_string"
}
```

### Réponse 200

```json
{
  "access_token": "token_string",
  "expires_in": 3600,
  "token_type": "Bearer"
}
```

---

## 5. Endpoint `/api/v1/users`

```http
GET /api/v1/users?page=1&limit=20 HTTP/1.1
Authorization: Bearer <token>
```

### Paramètres de pagination

| Paramètre | Type | Par défaut | Description |
|-----------|------|------------|-------------|
| `page` | integer | 1 | Numéro de page |
| `limit` | integer | 20 | Éléments par page |

### Réponse 200

```json
{
  "data": [
    {
      "id": "uuid",
      "email": "string",
      "name": "string",
      "role": "string",
      "status": "active|suspended|disabled|pending",
      "organization_id": "uuid",
      "created_at": "ISO-8601"
    }
  ],
  "total": 150,
  "page": 1,
  "limit": 20,
  "total_pages": 8
}
```

---

## 6. Endpoint `/api/v1/roles`

```http
GET /api/v1/roles HTTP/1.1
Authorization: Bearer <token>
```

### Réponse 200

```json
{
  "data": [
    {
      "id": "uuid",
      "name": "string",
      "description": "string",
      "is_system": true,
      "permissions": ["module:action:read", "module:action:write"]
    }
  ]
}
```

---

## 7. Endpoint `/api/v1/organizations/hierarchy`

Retourne l'arbre hiérarchique des organisations.

```http
GET /api/v1/organizations/hierarchy HTTP/1.1
Authorization: Bearer <token>
```

### Réponse 200

```json
{
  "id": "uuid",
  "name": "string",
  "level": "groupe|societe|etablissement|direction|service|equipe",
  "parent_id": "uuid|null",
  "children": [ "..."]
}
```

---

## 8. Schéma OpenAPI fragment (YAML)

```yaml
openapi: 3.0.3
info:
  title: REFONTIQ Enterprise API
  version: 1.0.0
  description: API REST de REFONTIQ Enterprise Management Platform
servers:
  - url: http://localhost:8080/api/v1

components:
  securitySchemes:
    bearerAuth:
      type: http
      scheme: bearer
      bearerFormat: JWT
  schemas:
    User:
      type: object
      required: [id, email, role, status]
      properties:
        id: {type: string, format: uuid}
        email: {type: string, format: email}
        role: {type: string, enum: [admin_principal, admin, direction, manager, comptable, rh, employe, auditeur, lecteur]}
        status: {type: string, enum: [active, suspended, disabled, pending]}
        organization_id: {type: string, format: uuid}
        created_at: {type: string, format: date-time}

security:
  - bearerAuth: []

paths:
  /health:
    get:
      summary: Vérification de santé
      operationId: health
      responses:
        '200': {description: OK}
        '503': {description: Service dégradé}
  /auth/login:
    post:
      summary: Authentification
      operationId: login
      requestBody:
        required: true
        content:
          application/json:
            schema:
              type: object
              required: [email, password]
              properties:
                email: {type: string}
                password: {type: string}
                remember_me: {type: boolean, default: false}
      responses:
        '200': {description: Authentifié}
        '401': {description: Identifiants invalides}
```

