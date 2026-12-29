# REFONTIQ Enterprise — frontend (PHASE 1)

Socle minimal Vite + React 19 + TypeScript strict. Design définitif : PHASE 4
(référence visuelle du propriétaire). Le composant `src/App.tsx` vérifie la
connexion au backend (route `GET /api/v1/health`, proxyé vers
`http://127.0.0.1:8080`) et affiche le statut ; si le backend ne tourne pas,
« API injoignable » est le comportement attendu.

## Commandes

```powershell
npm install
npm run dev       # http://localhost:5173
npm run build     # sortie : dist/
npm run preview
npm test          # vitest (smoke)
```

Typecheck : `npx --no-install tsc --noEmit`.

Versions figées (installées le 2026-12-29) : react 19.3.1, vite 5.4.21,
@vitejs/plugin-react 5.2.0, typescript 5.9.3, vitest 2.1.9,
@testing-library/react 16.3.3, jsdom 31.3.0.
Détail : `"type": "module"` est requis dans `package.json` (plugin-react v5
ESM-only). Sur ce poste, le serveur Vite écoute en pratique sur `localhost`
(IPv6 ::1) ; utiliser `http://localhost:5173`.

État vérifié le 2026-12-29 : build OK, typecheck OK, serveur dev OK (HTTP 200
port 5173), 1 test de smoke OK. Détails :
`G:\Projets\REFONTIQ-ENTERPRISE\docs\ENVIRONMENT_SETUP.md` §7.
