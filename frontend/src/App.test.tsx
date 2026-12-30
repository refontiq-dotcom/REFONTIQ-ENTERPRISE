import { render, screen, waitFor } from '@testing-library/react'
import { MemoryRouter } from 'react-router-dom'
import { describe, expect, it, vi } from 'vitest'
import App from './App'

// Test de smoke (PHASE 4) : le routage App se rend et la route protégée
// renvoie vers la page de login en l'absence de jeton.
describe('App', () => {
  it('redirige vers la page de login quand l\'utilisateur n\'est pas authentifié', () => {
    const store: Record<string, string> = {}
    vi.stubGlobal('localStorage', {
      getItem: (key: string) => (key in store ? store[key] : null),
      setItem: (key: string, value: string) => { store[key] = value },
      removeItem: (key: string) => { delete store[key] },
    })
    render(
      <MemoryRouter initialEntries={['/dashboard']}>
        <App />
      </MemoryRouter>
    )
    return waitFor(() => {
      expect(screen.getByText('REFONTIQ Enterprise')).toBeTruthy()
      expect(screen.getByPlaceholderText('admin@refontiq.com')).toBeTruthy()
    })
  })
})