// Layout d'application : navigation latérale + contenu

import { CSSProperties } from 'react';
import { NavLink, Outlet, useNavigate } from 'react-router-dom';
import { useAuth } from '@/context/AuthContext';

const NAV_ITEMS = [
  { to: '/dashboard', label: 'Tableau de bord' },
  { to: '/users', label: 'Utilisateurs' },
  { to: '/roles', label: 'Rôles' },
  { to: '/permissions', label: 'Permissions' },
  { to: '/organization', label: 'Organisation' },
];

const linkStyle = (isActive: boolean): CSSProperties => ({
  display: 'block',
  padding: '0.6rem 0.75rem',
  borderRadius: '4px',
  color: isActive ? '#fff' : '#333',
  backgroundColor: isActive ? '#0066cc' : 'transparent',
  textDecoration: 'none',
  fontSize: '0.9375rem',
  marginBottom: '0.25rem',
});

export function AppLayout() {
  const { user, logout } = useAuth();
  const navigate = useNavigate();

  const handleLogout = async () => {
    await logout();
    navigate('/login');
  };

  return (
    <div style={{ display: 'flex', minHeight: '100vh', backgroundColor: '#f5f5f5' }}>
      <nav
        style={{
          width: 220,
          background: '#1f2937',
          color: '#fff',
          padding: '1.5rem 1rem',
          display: 'flex',
          flexDirection: 'column',
        }}
      >
        <div style={{ marginBottom: '1.5rem' }}>
          <strong style={{ fontSize: '1rem' }}>REFONTIQ Enterprise</strong>
        </div>
        {NAV_ITEMS.map((item) => (
          <NavLink key={item.to} to={item.to} style={({ isActive }) => linkStyle(isActive)}>
            {item.label}
          </NavLink>
        ))}
        <div style={{ marginTop: 'auto', paddingTop: '1rem', borderTop: '1px solid #374151' }}>
          <div style={{ fontSize: '0.8125rem', color: '#9ca3af', marginBottom: '0.5rem' }}>
            {user?.full_name || user?.email}
          </div>
          <button
            onClick={handleLogout}
            style={{
              width: '100%',
              padding: '0.5rem',
              backgroundColor: '#dc2626',
              color: 'white',
              border: 'none',
              borderRadius: '4px',
              cursor: 'pointer',
              fontSize: '0.875rem',
            }}
          >
            Déconnexion
          </button>
        </div>
      </nav>
      <main style={{ flex: 1, padding: '2rem' }}>
        <Outlet />
      </main>
    </div>
  );
}