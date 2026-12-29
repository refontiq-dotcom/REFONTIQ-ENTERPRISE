import { useEffect, useState } from 'react'

// REFONTIQ Enterprise — frontend minimal (PHASE 1).
// Vérifie la connexion frontend -> API backend (route de santé).
// Le système de design (PHASE 4) sera construit à partir de la référence visuelle officielle.

export default function App() {
  const [apiState, setApiState] = useState<string>('en attente…')
  const [payload, setPayload] = useState<string>('')

  useEffect(() => {
    fetch('/api/v1/health')
      .then((r) => r.json())
      .then((d) => {
        setApiState(`API : ${d.status}${d.database === 'ok' ? ' (base OK)' : ' (base KO)'}`)
        setPayload(JSON.stringify(d))
      })
      .catch((e) => setApiState(`API injoignable (${e.message})`))
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  return (
    <main style={{ fontFamily: 'system-ui, sans-serif', padding: '2rem', maxWidth: 720, margin: '0 auto' }}>
      <h1>REFONTIQ Enterprise — socle frontend (PHASE 1)</h1>
      <p>{apiState}</p>
      <pre>{payload}</pre>
    </main>
  )
}
