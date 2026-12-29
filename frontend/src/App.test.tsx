import { render, screen, waitFor } from '@testing-library/react'
import { describe, expect, it, vi } from 'vitest'
import App from './App'

// Test de smoke (PHASE 1) : le composant App se rend et gère le cas
// "API injoignable" (fetch en échec). Le fetch vers le backend réel
// sera validé en PHASE 1b.
describe('App', () => {
  it('affiche le titre et le statut "API injoignable" quand le fetch échoue', async () => {
    vi.stubGlobal('fetch', vi.fn(() => Promise.reject(new Error('network'))))
    render(<App />)
    expect(screen.getByText('REFONTIQ Enterprise — socle frontend (PHASE 1)')).toBeTruthy()
    await waitFor(() => {
      expect(screen.getByText(/API injoignable/)).toBeTruthy()
    })
  })
})
