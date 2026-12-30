// Page CRUD Permissions

import { useEffect, useState, CSSProperties, FormEvent } from 'react';
import { permissionsApi } from '@/services/api';
import { Permission, CreatePermissionRequest } from '@/types/api';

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

const MODULES = ['user', 'role', 'permission', 'company', 'department', 'team', 'employee', 'admin'];
const ACTIONS = ['read', 'write', 'delete', 'manage'];

export function PermissionsPage() {
  const [permissions, setPermissions] = useState<Permission[]>([]);
  const [error, setError] = useState('');
  const [showForm, setShowForm] = useState(false);
  const [editing, setEditing] = useState<Permission | null>(null);
  const [form, setForm] = useState({ code: '', description: '', module: '', action: '' });

  const load = () => {
    permissionsApi.list().then(setPermissions).catch((e) => setError(e instanceof Error ? e.message : 'Erreur'));
  };

  useEffect(load, []);

  const resetForm = () => {
    setForm({ code: '', description: '', module: '', action: '' });
    setEditing(null);
    setShowForm(false);
  };

  const startEdit = (p: Permission) => {
    setEditing(p);
    setForm({ code: p.code, description: p.description, module: p.module, action: p.action });
    setShowForm(true);
  };

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    setError('');
    try {
      const data: CreatePermissionRequest = {
        code: form.code,
        description: form.description,
        module: form.module,
        action: form.action,
      };
      if (editing) {
        await permissionsApi.update(editing.id, { description: form.description });
      } else {
        await permissionsApi.create(data);
      }
      resetForm();
      load();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Erreur lors de l\'enregistrement');
    }
  };

  const handleDelete = async (id: string) => {
    if (!window.confirm('Supprimer cette permission ?')) return;
    try {
      await permissionsApi.delete(id);
      load();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Erreur de suppression');
    }
  };

  return (
    <div>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '1.5rem' }}>
        <h1 style={{ color: '#333' }}>Permissions</h1>
        <button
          onClick={() => (editing ? resetForm() : setShowForm(true))}
          style={{ padding: '0.5rem 1rem', backgroundColor: '#0066cc', color: 'white', border: 'none', borderRadius: '4px', cursor: 'pointer' }}
        >
          {editing ? 'Annuler' : '+ Nouvelle permission'}
        </button>
      </div>

      {error && <div style={{ backgroundColor: '#fee', color: '#c00', padding: '0.75rem', borderRadius: '4px', marginBottom: '1rem' }}>{error}</div>}

      {showForm && (
        <form
          onSubmit={handleSubmit}
          style={{ background: 'white', padding: '1.5rem', borderRadius: '8px', marginBottom: '1.5rem', boxShadow: '0 1px 4px rgba(0,0,0,0.08)', display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '1rem' }}
        >
          <h2 style={{ gridColumn: '1 / -1', fontSize: '1rem', color: '#333', margin: 0 }}>{editing ? `Modifier ${editing.code}` : 'Nouvelle permission'}</h2>
          <div>
            <label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Code (ex: user:write)</label>
            <input value={form.code} onChange={(e) => setForm({ ...form, code: e.target.value })} disabled={!!editing} required style={inputStyle} />
          </div>
          <div>
            <label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Description</label>
            <input value={form.description} onChange={(e) => setForm({ ...form, description: e.target.value })} style={inputStyle} />
          </div>
          <div>
            <label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Module</label>
            <select value={form.module} onChange={(e) => setForm({ ...form, module: e.target.value })} required style={inputStyle}>
              {MODULES.map((m) => <option key={m} value={m}>{m}</option>)}
            </select>
          </div>
          <div>
            <label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Action</label>
            <select value={form.action} onChange={(e) => setForm({ ...form, action: e.target.value })} required style={inputStyle}>
              {ACTIONS.map((a) => <option key={a} value={a}>{a}</option>)}
            </select>
          </div>
          <div style={{ gridColumn: '1 / -1', display: 'flex', gap: '0.75rem' }}>
            <button type="submit" style={{ padding: '0.5rem 1.5rem', backgroundColor: '#0066cc', color: 'white', border: 'none', borderRadius: '4px', cursor: 'pointer' }}>Enregistrer</button>
            <button type="button" onClick={resetForm} style={{ padding: '0.5rem 1.5rem', backgroundColor: '#e5e7eb', color: '#333', border: 'none', borderRadius: '4px', cursor: 'pointer' }}>Annuler</button>
          </div>
        </form>
      )}

      <div style={{ background: 'white', borderRadius: '8px', boxShadow: '0 1px 4px rgba(0,0,0,0.08)', overflow: 'hidden' }}>
        <table style={{ width: '100%', borderCollapse: 'collapse' }}>
          <thead>
            <tr>
              <th style={thStyle}>Code</th>
              <th style={thStyle}>Description</th>
              <th style={thStyle}>Module</th>
              <th style={thStyle}>Action</th>
              <th style={thStyle}></th>
            </tr>
          </thead>
          <tbody>
            {permissions.map((p) => (
              <tr key={p.id} style={{ borderBottom: '1px solid #f3f4f6' }}>
                <td style={{ padding: '0.75rem', fontSize: '0.9375rem', fontFamily: 'monospace' }}>{p.code}</td>
                <td style={{ padding: '0.75rem', fontSize: '0.875rem', color: '#6b7280' }}>{p.description}</td>
                <td style={{ padding: '0.75rem', fontSize: '0.875rem' }}>
                  <span style={{ background: '#eff6ff', color: '#0066cc', padding: '0.125rem 0.5rem', borderRadius: '4px', fontSize: '0.75rem' }}>{p.module}</span>
                </td>
                <td style={{ padding: '0.75rem', fontSize: '0.875rem' }}>
                  <span style={{ background: '#f0fdf4', color: '#166534', padding: '0.125rem 0.5rem', borderRadius: '4px', fontSize: '0.75rem' }}>{p.action}</span>
                </td>
                <td style={{ padding: '0.75rem', textAlign: 'right', whiteSpace: 'nowrap' }}>
                  <button onClick={() => startEdit(p)} style={{ padding: '0.25rem 0.5rem', marginRight: '0.25rem', backgroundColor: '#f3f4f6', border: 'none', borderRadius: '4px', cursor: 'pointer', fontSize: '0.75rem' }}>Modifier</button>
                  <button onClick={() => handleDelete(p.id)} style={{ padding: '0.25rem 0.5rem', backgroundColor: '#fee2e2', color: '#991b1b', border: 'none', borderRadius: '4px', cursor: 'pointer', fontSize: '0.75rem' }}>Suppr.</button>
                </td>
              </tr>
            ))}
            {permissions.length === 0 && (
              <tr><td colSpan={5} style={{ padding: '1.5rem', textAlign: 'center', color: '#6b7280' }}>Aucune permission</td></tr>
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}