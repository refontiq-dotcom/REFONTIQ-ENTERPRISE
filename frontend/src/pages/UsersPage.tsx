// Page CRUD Utilisateurs

import { useEffect, useState, CSSProperties, FormEvent } from 'react';
import { usersApi } from '@/services/api';
import { User, CreateUserRequest, UpdateUserRequest } from '@/types/api';

const inputStyle: CSSProperties = {
  padding: '0.5rem 0.75rem',
  border: '1px solid #ddd',
  borderRadius: '4px',
  fontSize: '0.9375rem',
  width: '100%',
  boxSizing: 'border-box',
};

const thStyle: CSSProperties = {
  textAlign: 'left',
  padding: '0.5rem 0.75rem',
  borderBottom: '2px solid #e5e7eb',
  fontSize: '0.8125rem',
  textTransform: 'uppercase',
  color: '#6b7280',
};

export function UsersPage() {
  const [users, setUsers] = useState<User[]>([]);
  const [error, setError] = useState('');
  const [showForm, setShowForm] = useState(false);
  const [editing, setEditing] = useState<User | null>(null);
  const [form, setForm] = useState({
    email: '',
    password: '',
    first_name: '',
    last_name: '',
    status: 'active' as User['status'],
  });

  const load = () => {
    usersApi.list()
      .then(setUsers)
      .catch((e) => setError(e instanceof Error ? e.message : 'Erreur de chargement'));
  };

  useEffect(load, []);

  const resetForm = () => {
    setForm({ email: '', password: '', first_name: '', last_name: '', status: 'active' });
    setEditing(null);
    setShowForm(false);
  };

  const startEdit = (u: User) => {
    setEditing(u);
    setForm({
      email: u.email,
      password: '',
      first_name: u.first_name ?? '',
      last_name: u.last_name ?? '',
      status: u.status,
    });
    setShowForm(true);
  };

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    setError('');
    try {
      if (editing) {
        const data: UpdateUserRequest = {
          first_name: form.first_name || undefined,
          last_name: form.last_name || undefined,
          status: form.status,
        };
        await usersApi.update(editing.id, data);
      } else {
        const data: CreateUserRequest = {
          email: form.email,
          password: form.password,
          first_name: form.first_name || undefined,
          last_name: form.last_name || undefined,
        };
        await usersApi.create(data);
      }
      resetForm();
      load();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Erreur lors de l\'enregistrement');
    }
  };

  const handleDelete = async (id: string) => {
    if (!window.confirm('Supprimer cet utilisateur ?')) return;
    try {
      await usersApi.delete(id);
      load();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Erreur de suppression');
    }
  };

  return (
    <div>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '1.5rem' }}>
        <h1 style={{ color: '#333' }}>Utilisateurs</h1>
        <button
          onClick={() => (editing ? resetForm() : setShowForm(true))}
          style={{
            padding: '0.5rem 1rem',
            backgroundColor: '#0066cc',
            color: 'white',
            border: 'none',
            borderRadius: '4px',
            cursor: 'pointer',
          }}
        >
          {editing ? 'Annuler' : '+ Nouvel utilisateur'}
        </button>
      </div>

      {error && (
        <div style={{ backgroundColor: '#fee', color: '#c00', padding: '0.75rem', borderRadius: '4px', marginBottom: '1rem' }}>
          {error}
        </div>
      )}

      {showForm && (
        <form
          onSubmit={handleSubmit}
          style={{
            background: 'white',
            padding: '1.5rem',
            borderRadius: '8px',
            marginBottom: '1.5rem',
            boxShadow: '0 1px 4px rgba(0,0,0,0.08)',
            display: 'grid',
            gridTemplateColumns: '1fr 1fr',
            gap: '1rem',
          }}
        >
          <h2 style={{ gridColumn: '1 / -1', fontSize: '1rem', color: '#333', margin: 0 }}>
            {editing ? `Modifier ${editing.email}` : 'Nouvel utilisateur'}
          </h2>
          <div>
            <label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Email</label>
            <input
              value={form.email}
              onChange={(e) => setForm({ ...form, email: e.target.value })}
              disabled={!!editing}
              required
              style={inputStyle}
            />
          </div>
          <div>
            <label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>
              Mot de passe {editing ? '(laisser vide pour conserver)' : ''}
            </label>
            <input
              type="password"
              value={form.password}
              onChange={(e) => setForm({ ...form, password: e.target.value })}
              required={!editing}
              style={inputStyle}
            />
          </div>
          <div>
            <label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Prénom</label>
            <input
              value={form.first_name}
              onChange={(e) => setForm({ ...form, first_name: e.target.value })}
              style={inputStyle}
            />
          </div>
          <div>
            <label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Nom</label>
            <input
              value={form.last_name}
              onChange={(e) => setForm({ ...form, last_name: e.target.value })}
              style={inputStyle}
            />
          </div>
          <div>
            <label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Statut</label>
            <select
              value={form.status}
              onChange={(e) => setForm({ ...form, status: e.target.value as User['status'] })}
              style={inputStyle}
            >
              <option value="active">Actif</option>
              <option value="inactive">Inactif</option>
              <option value="pending">En attente</option>
              <option value="suspended">Suspendu</option>
            </select>
          </div>
          <div style={{ gridColumn: '1 / -1', display: 'flex', gap: '0.75rem' }}>
            <button
              type="submit"
              style={{
                padding: '0.5rem 1.5rem',
                backgroundColor: '#0066cc',
                color: 'white',
                border: 'none',
                borderRadius: '4px',
                cursor: 'pointer',
              }}
            >
              Enregistrer
            </button>
            <button
              type="button"
              onClick={resetForm}
              style={{
                padding: '0.5rem 1.5rem',
                backgroundColor: '#e5e7eb',
                color: '#333',
                border: 'none',
                borderRadius: '4px',
                cursor: 'pointer',
              }}
            >
              Annuler
            </button>
          </div>
        </form>
      )}

      <div style={{ background: 'white', borderRadius: '8px', boxShadow: '0 1px 4px rgba(0,0,0,0.08)', overflow: 'hidden' }}>
        <table style={{ width: '100%', borderCollapse: 'collapse' }}>
          <thead>
            <tr>
              <th style={thStyle}>Email</th>
              <th style={thStyle}>Nom</th>
              <th style={thStyle}>Statut</th>
              <th style={thStyle}>Créé le</th>
              <th style={thStyle}></th>
            </tr>
          </thead>
          <tbody>
            {users.map((u) => (
              <tr key={u.id} style={{ borderBottom: '1px solid #f3f4f6' }}>
                <td style={{ padding: '0.75rem', fontSize: '0.9375rem' }}>{u.email}</td>
                <td style={{ padding: '0.75rem', fontSize: '0.9375rem' }}>{u.full_name || '—'}</td>
                <td style={{ padding: '0.75rem', fontSize: '0.875rem' }}>
                  <span
                    style={{
                      padding: '0.125rem 0.5rem',
                      borderRadius: '999px',
                      fontSize: '0.75rem',
                      backgroundColor: u.status === 'active' ? '#dcfce7' : u.status === 'suspended' ? '#fee2e2' : '#e5e7eb',
                      color: u.status === 'active' ? '#166534' : u.status === 'suspended' ? '#991b1b' : '#374151',
                    }}
                  >
                    {u.status}
                  </span>
                </td>
                <td style={{ padding: '0.75rem', fontSize: '0.8125rem', color: '#6b7280' }}>
                  {new Date(u.created_at).toLocaleDateString('fr-FR')}
                </td>
                <td style={{ padding: '0.75rem', textAlign: 'right', whiteSpace: 'nowrap' }}>
                  <button
                    onClick={() => startEdit(u)}
                    style={{
                      padding: '0.25rem 0.75rem',
                      marginRight: '0.5rem',
                      backgroundColor: '#f3f4f6',
                      border: 'none',
                      borderRadius: '4px',
                      cursor: 'pointer',
                      fontSize: '0.8125rem',
                    }}
                  >
                    Modifier
                  </button>
                  <button
                    onClick={() => handleDelete(u.id)}
                    style={{
                      padding: '0.25rem 0.75rem',
                      backgroundColor: '#fee2e2',
                      color: '#991b1b',
                      border: 'none',
                      borderRadius: '4px',
                      cursor: 'pointer',
                      fontSize: '0.8125rem',
                    }}
                  >
                    Supprimer
                  </button>
                </td>
              </tr>
            ))}
            {users.length === 0 && (
              <tr>
                <td colSpan={5} style={{ padding: '1.5rem', textAlign: 'center', color: '#6b7280' }}>
                  Aucun utilisateur
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}