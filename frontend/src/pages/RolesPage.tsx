// Page CRUD Rôles (avec gestion des permissions)

import { useEffect, useState, CSSProperties, FormEvent } from 'react';
import { rolesApi, permissionsApi } from '@/services/api';
import { Role, Permission, CreateRoleRequest } from '@/types/api';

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

export function RolesPage() {
  const [roles, setRoles] = useState<Role[]>([]);
  const [permissions, setPermissions] = useState<Permission[]>([]);
  const [error, setError] = useState('');
  const [showForm, setShowForm] = useState(false);
  const [editing, setEditing] = useState<Role | null>(null);
  const [selectedRole, setSelectedRole] = useState<Role | null>(null);
  const [rolePerms, setRolePerms] = useState<Permission[]>([]);
  const [form, setForm] = useState({ name: '', description: '' });

  const load = () => {
    rolesApi.list().then(setRoles).catch((e) => setError(e instanceof Error ? e.message : 'Erreur'));
  };
  const loadPermissions = () => {
    permissionsApi.list().then(setPermissions).catch(() => {});
  };

  useEffect(() => {
    load();
    loadPermissions();
  }, []);

  const loadRolePermissions = async (role: Role) => {
    setSelectedRole(role);
    try {
      const perms = await rolesApi.getPermissions(role.id);
      setRolePerms(perms);
    } catch {
      setRolePerms([]);
    }
  };

  const resetForm = () => {
    setForm({ name: '', description: '' });
    setEditing(null);
    setShowForm(false);
  };

  const startEdit = (r: Role) => {
    setEditing(r);
    setForm({ name: r.name, description: r.description });
    setShowForm(true);
  };

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    setError('');
    try {
      if (editing) {
        await rolesApi.update(editing.id, { name: form.name, description: form.description });
      } else {
        const data: CreateRoleRequest = { name: form.name, description: form.description };
        await rolesApi.create(data);
      }
      resetForm();
      load();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Erreur lors de l\'enregistrement');
    }
  };

  const handleDelete = async (id: string) => {
    if (!window.confirm('Supprimer ce rôle ?')) return;
    try {
      await rolesApi.delete(id);
      load();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Erreur de suppression');
    }
  };

  const togglePermission = async (permId: string, checked: boolean) => {
    if (!selectedRole) return;
    const current = rolePerms.map((p) => p.id);
    const next = checked ? [...current, permId] : current.filter((id) => id !== permId);
    try {
      const updated = await rolesApi.setPermissions(selectedRole.id, { permission_ids: next });
      setRolePerms(updated);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Erreur lors de la mise à jour des permissions');
    }
  };

  return (
    <div>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '1.5rem' }}>
        <h1 style={{ color: '#333' }}>Rôles</h1>
        <button
          onClick={() => (editing ? resetForm() : setShowForm(true))}
          style={{ padding: '0.5rem 1rem', backgroundColor: '#0066cc', color: 'white', border: 'none', borderRadius: '4px', cursor: 'pointer' }}
        >
          {editing ? 'Annuler' : '+ Nouveau rôle'}
        </button>
      </div>

      {error && (
        <div style={{ backgroundColor: '#fee', color: '#c00', padding: '0.75rem', borderRadius: '4px', marginBottom: '1rem' }}>{error}</div>
      )}

      {showForm && (
        <form
          onSubmit={handleSubmit}
          style={{ background: 'white', padding: '1.5rem', borderRadius: '8px', marginBottom: '1.5rem', boxShadow: '0 1px 4px rgba(0,0,0,0.08)', display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '1rem' }}
        >
          <h2 style={{ gridColumn: '1 / -1', fontSize: '1rem', color: '#333', margin: 0 }}>{editing ? `Modifier ${editing.name}` : 'Nouveau rôle'}</h2>
          <div>
            <label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Nom</label>
            <input value={form.name} onChange={(e) => setForm({ ...form, name: e.target.value })} required style={inputStyle} />
          </div>
          <div>
            <label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Description</label>
            <input value={form.description} onChange={(e) => setForm({ ...form, description: e.target.value })} style={inputStyle} />
          </div>
          <div style={{ gridColumn: '1 / -1', display: 'flex', gap: '0.75rem' }}>
            <button type="submit" style={{ padding: '0.5rem 1.5rem', backgroundColor: '#0066cc', color: 'white', border: 'none', borderRadius: '4px', cursor: 'pointer' }}>Enregistrer</button>
            <button type="button" onClick={resetForm} style={{ padding: '0.5rem 1.5rem', backgroundColor: '#e5e7eb', color: '#333', border: 'none', borderRadius: '4px', cursor: 'pointer' }}>Annuler</button>
          </div>
        </form>
      )}

      <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '1.5rem', alignItems: 'start' }}>
        <div style={{ background: 'white', borderRadius: '8px', boxShadow: '0 1px 4px rgba(0,0,0,0.08)', overflow: 'hidden' }}>
          <table style={{ width: '100%', borderCollapse: 'collapse' }}>
            <thead>
              <tr>
                <th style={thStyle}>Nom</th>
                <th style={thStyle}>Description</th>
                <th style={thStyle}></th>
              </tr>
            </thead>
            <tbody>
              {roles.map((r) => (
                <tr key={r.id} style={{ borderBottom: '1px solid #f3f4f6' }}>
                  <td style={{ padding: '0.75rem', fontSize: '0.9375rem', fontWeight: 500 }}>{r.name}</td>
                  <td style={{ padding: '0.75rem', fontSize: '0.875rem', color: '#6b7280' }}>{r.description || '—'}</td>
                  <td style={{ padding: '0.75rem', textAlign: 'right', whiteSpace: 'nowrap' }}>
                    <button onClick={() => loadRolePermissions(r)} style={{ padding: '0.25rem 0.5rem', marginRight: '0.25rem', backgroundColor: '#eff6ff', color: '#0066cc', border: 'none', borderRadius: '4px', cursor: 'pointer', fontSize: '0.75rem' }}>Permissions</button>
                    <button onClick={() => startEdit(r)} style={{ padding: '0.25rem 0.5rem', marginRight: '0.25rem', backgroundColor: '#f3f4f6', border: 'none', borderRadius: '4px', cursor: 'pointer', fontSize: '0.75rem' }}>Modifier</button>
                    <button onClick={() => handleDelete(r.id)} style={{ padding: '0.25rem 0.5rem', backgroundColor: '#fee2e2', color: '#991b1b', border: 'none', borderRadius: '4px', cursor: 'pointer', fontSize: '0.75rem' }}>Suppr.</button>
                  </td>
                </tr>
              ))}
              {roles.length === 0 && (
                <tr><td colSpan={3} style={{ padding: '1.5rem', textAlign: 'center', color: '#6b7280' }}>Aucun rôle</td></tr>
              )}
            </tbody>
          </table>
        </div>

        {selectedRole && (
          <div style={{ background: 'white', borderRadius: '8px', boxShadow: '0 1px 4px rgba(0,0,0,0.08)', padding: '1.5rem' }}>
            <h2 style={{ fontSize: '1rem', color: '#333', marginTop: 0 }}>Permissions de « {selectedRole.name} »</h2>
            <p style={{ fontSize: '0.8125rem', color: '#6b7280' }}>Cochez les permissions accordées à ce rôle :</p>
            <div style={{ display: 'flex', flexDirection: 'column', gap: '0.5rem', maxHeight: '300px', overflowY: 'auto' }}>
              {permissions.map((p) => {
                const checked = rolePerms.some((rp) => rp.id === p.id);
                return (
                  <label key={p.id} style={{ display: 'flex', alignItems: 'center', gap: '0.5rem', fontSize: '0.875rem' }}>
                    <input type="checkbox" checked={checked} onChange={(e) => togglePermission(p.id, e.target.checked)} />
                    <span style={{ fontFamily: 'monospace' }}>{p.code}</span>
                    <span style={{ color: '#9ca3af', fontSize: '0.75rem' }}>({p.module}:{p.action})</span>
                  </label>
                );
              })}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}