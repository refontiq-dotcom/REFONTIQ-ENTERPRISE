// Dashboard Page - displays admin stats and user info

import { useEffect, useState } from 'react';
import { useAuth } from '@/context/AuthContext';
import { adminApi } from '@/services/api';
import { AdminStats } from '@/types/api';

export function DashboardPage() {
  const { user, logout } = useAuth();
  const [stats, setStats] = useState<AdminStats | null>(null);
  const [error, setError] = useState('');

  useEffect(() => {
    adminApi.getStats()
      .then(setStats)
      .catch((e) => setError(e instanceof Error ? e.message : 'Erreur de chargement des statistiques'));
  }, []);

  const handleLogout = async () => {
    await logout();
  };

  return (
    <div style={{ minHeight: '100vh', backgroundColor: '#f5f5f5', padding: '2rem' }}>
      <div style={{ maxWidth: 1200, margin: '0 auto' }}>
        <header style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '2rem' }}>
          <div>
            <h1 style={{ color: '#333', marginBottom: '0.25rem' }}>REFONTIQ Enterprise — Dashboard</h1>
            {user && (
              <p style={{ color: '#666', fontSize: '0.875rem' }}>
                Connecté en tant que {user.full_name || user.email}
              </p>
            )}
          </div>
          <button
            onClick={handleLogout}
            style={{
              padding: '0.5rem 1rem',
              backgroundColor: '#c00',
              color: 'white',
              border: 'none',
              borderRadius: '4px',
              cursor: 'pointer',
            }}
          >
            Déconnexion
          </button>
        </header>

        {error && (
          <div style={{ backgroundColor: '#fee', color: '#c00', padding: '0.75rem', borderRadius: '4px', marginBottom: '1rem' }}>
            {error}
          </div>
        )}

        {stats ? (
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(160px, 1fr))', gap: '1rem' }}>
            {[
              { label: 'Utilisateurs', value: stats.users },
              { label: 'Sociétés', value: stats.companies },
              { label: 'Départements', value: stats.departments },
              { label: 'Équipes', value: stats.teams },
              { label: 'Employés', value: stats.employees },
              { label: 'Rôles', value: stats.roles },
              { label: 'Permissions', value: stats.permissions },
            ].map((item) => (
              <div key={item.label} style={{ background: 'white', padding: '1.5rem', borderRadius: '8px', boxShadow: '0 1px 4px rgba(0,0,0,0.08)' }}>
                <div style={{ fontSize: '2rem', fontWeight: 700, color: '#0066cc' }}>{item.value}</div>
                <div style={{ color: '#666', fontSize: '0.875rem' }}>{item.label}</div>
              </div>
            ))}
          </div>
        ) : !error ? (
          <p>Chargement des statistiques...</p>
        ) : null}
      </div>
    </div>
  );
}