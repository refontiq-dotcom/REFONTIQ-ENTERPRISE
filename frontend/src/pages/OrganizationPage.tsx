// Page Organisation (Companies, Departments, Teams, Employees)

import { useEffect, useState, CSSProperties, FormEvent } from 'react';
import { companiesApi, departmentsApi, teamsApi, employeesApi } from '@/services/api';
import { Company, Department, Team, Employee, CreateCompanyRequest, CreateDepartmentRequest, CreateTeamRequest, CreateEmployeeRequest, UpdateCompanyRequest, UpdateDepartmentRequest, UpdateTeamRequest, UpdateEmployeeRequest } from '@/types/api';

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

const tabs = [
  { id: 'companies', label: 'Sociétés' },
  { id: 'departments', label: 'Départements' },
  { id: 'teams', label: 'Équipes' },
  { id: 'employees', label: 'Employés' },
] as const;

type TabId = typeof tabs[number]['id'];

export function OrganizationPage() {
  const [activeTab, setActiveTab] = useState<TabId>('companies');
  const [error, setError] = useState('');
  const [showForm, setShowForm] = useState(false);
  const [editing, setEditing] = useState<string | null>(null);

  // Data
  const [companies, setCompanies] = useState<Company[]>([]);
  const [departments, setDepartments] = useState<Department[]>([]);
  const [teams, setTeams] = useState<Team[]>([]);
  const [employees, setEmployees] = useState<Employee[]>([]);

  // Form state
  const [companyForm, setCompanyForm] = useState({ name: '', domain: '' });
  const [deptForm, setDeptForm] = useState({ name: '', description: '', company_id: '' });
  const [teamForm, setTeamForm] = useState({ name: '', description: '', department_id: '' });
  const [empForm, setEmpForm] = useState({ user_id: '', team_id: '', position: '', hire_date: new Date().toISOString().split('T')[0] });

  const loadCompanies = () => { companiesApi.list().then(setCompanies).catch((e) => setError(e instanceof Error ? e.message : 'Erreur')); };
  const loadDepartments = () => { companiesApi.listDepartments(deptForm.company_id || companies[0]?.id || '').then(setDepartments).catch(() => {}); };
  const loadTeams = () => { departmentsApi.listTeams(teamForm.department_id || departments[0]?.id || '').then(setTeams).catch(() => {}); };
  const loadEmployees = () => { teamsApi.listEmployees(empForm.team_id || teams[0]?.id || '').then(setEmployees).catch(() => {}); };

  useEffect(() => { if (activeTab === 'departments') loadDepartments(); }, [activeTab, deptForm.company_id]);
  useEffect(() => { if (activeTab === 'teams') loadTeams(); }, [activeTab, teamForm.department_id]);
  useEffect(() => { if (activeTab === 'employees') loadEmployees(); }, [activeTab, empForm.team_id]);

  const reset = () => {
    setShowForm(false);
    setEditing(null);
  };

  // Handlers Companies
  const handleCompanySubmit = async (e: FormEvent) => {
    e.preventDefault();
    setError('');
    try {
      if (editing) {
        await companiesApi.update(editing, { name: companyForm.name, domain: companyForm.domain || undefined });
      } else {
        await companiesApi.create({ name: companyForm.name, domain: companyForm.domain || undefined });
      }
      reset(); loadCompanies();
    } catch (err) { setError(err instanceof Error ? err.message : 'Erreur'); }
  };
  const handleCompanyDelete = async (id: string) => { if (!confirm('Supprimer ?')) return; await companiesApi.delete(id); loadCompanies(); };

  // Handlers Departments
  const handleDeptSubmit = async (e: FormEvent) => {
    e.preventDefault();
    setError('');
    try {
      if (editing) await departmentsApi.update(editing, { name: deptForm.name, description: deptForm.description || undefined });
      else await companiesApi.createDepartment(deptForm.company_id, { name: deptForm.name, description: deptForm.description || undefined });
      reset(); loadDepartments();
    } catch (err) { setError(err instanceof Error ? err.message : 'Erreur'); }
  };
  const handleDeptDelete = async (id: string) => { if (!confirm('Supprimer ?')) return; await departmentsApi.delete(id); loadDepartments(); };

  // Handlers Teams
  const handleTeamSubmit = async (e: FormEvent) => {
    e.preventDefault();
    setError('');
    try {
      if (editing) await teamsApi.update(editing, { name: teamForm.name, description: teamForm.description || undefined });
      else await departmentsApi.createTeam(teamForm.department_id, { name: teamForm.name, description: teamForm.description || undefined });
      reset(); loadTeams();
    } catch (err) { setError(err instanceof Error ? err.message : 'Erreur'); }
  };
  const handleTeamDelete = async (id: string) => { if (!confirm('Supprimer ?')) return; await teamsApi.delete(id); loadTeams(); };

  // Handlers Employees
  const handleEmpSubmit = async (e: FormEvent) => {
    e.preventDefault();
    setError('');
    try {
      const data: CreateEmployeeRequest = {
        user_id: empForm.user_id,
        team_id: empForm.team_id,
        position: empForm.position || undefined,
        hire_date: empForm.hire_date,
      };
      if (editing) await employeesApi.update(editing, { position: empForm.position || undefined, team_id: empForm.team_id || undefined });
      else await teamsApi.createEmployee(empForm.team_id, data);
      reset(); loadEmployees();
    } catch (err) { setError(err instanceof Error ? err.message : 'Erreur'); }
  };
  const handleEmpDelete = async (id: string) => { if (!confirm('Supprimer ?')) return; await employeesApi.delete(id); loadEmployees(); };

  const renderForm = () => {
    if (!showForm && !editing) return null;
    const common = (
      <div style={{ gridColumn: '1 / -1', display: 'flex', gap: '0.75rem' }}>
        <button type="submit" style={{ padding: '0.5rem 1.5rem', backgroundColor: '#0066cc', color: 'white', border: 'none', borderRadius: '4px', cursor: 'pointer' }}>Enregistrer</button>
        <button type="button" onClick={reset} style={{ padding: '0.5rem 1.5rem', backgroundColor: '#e5e7eb', color: '#333', border: 'none', borderRadius: '4px', cursor: 'pointer' }}>Annuler</button>
      </div>
    );
    switch (activeTab) {
      case 'companies':
        return (
          <form onSubmit={handleCompanySubmit} style={{ background: 'white', padding: '1.5rem', borderRadius: '8px', marginBottom: '1.5rem', boxShadow: '0 1px 4px rgba(0,0,0,0.08)', display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '1rem' }}>
            <h2 style={{ gridColumn: '1 / -1', fontSize: '1rem', color: '#333', margin: 0 }}>{editing ? `Modifier ${editing}` : 'Nouvelle société'}</h2>
            <div><label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Nom *</label><input value={companyForm.name} onChange={(e) => setCompanyForm({ ...companyForm, name: e.target.value })} required style={inputStyle} /></div>
            <div><label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Domaine</label><input value={companyForm.domain} onChange={(e) => setCompanyForm({ ...companyForm, domain: e.target.value })} style={inputStyle} /></div>
            {common}
          </form>
        );
      case 'departments':
        return (
          <form onSubmit={handleDeptSubmit} style={{ background: 'white', padding: '1.5rem', borderRadius: '8px', marginBottom: '1.5rem', boxShadow: '0 1px 4px rgba(0,0,0,0.08)', display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '1rem' }}>
            <h2 style={{ gridColumn: '1 / -1', fontSize: '1rem', color: '#333', margin: 0 }}>{editing ? `Modifier ${editing}` : 'Nouveau département'}</h2>
            <div><label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Société *</label><select value={deptForm.company_id} onChange={(e) => setDeptForm({ ...deptForm, company_id: e.target.value })} required style={inputStyle}>{companies.map((c) => <option key={c.id} value={c.id}>{c.name}</option>)}</select></div>
            <div><label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Nom *</label><input value={deptForm.name} onChange={(e) => setDeptForm({ ...deptForm, name: e.target.value })} required style={inputStyle} /></div>
            <div><label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Description</label><input value={deptForm.description} onChange={(e) => setDeptForm({ ...deptForm, description: e.target.value })} style={inputStyle} /></div>
            {common}
          </form>
        );
      case 'teams':
        return (
          <form onSubmit={handleTeamSubmit} style={{ background: 'white', padding: '1.5rem', borderRadius: '8px', marginBottom: '1.5rem', boxShadow: '0 1px 4px rgba(0,0,0,0.08)', display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '1rem' }}>
            <h2 style={{ gridColumn: '1 / -1', fontSize: '1rem', color: '#333', margin: 0 }}>{editing ? `Modifier ${editing}` : 'Nouvelle équipe'}</h2>
            <div><label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Département *</label><select value={teamForm.department_id} onChange={(e) => setTeamForm({ ...teamForm, department_id: e.target.value })} required style={inputStyle}>{departments.map((d) => <option key={d.id} value={d.id}>{d.name}</option>)}</select></div>
            <div><label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Nom *</label><input value={teamForm.name} onChange={(e) => setTeamForm({ ...teamForm, name: e.target.value })} required style={inputStyle} /></div>
            <div><label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Description</label><input value={teamForm.description} onChange={(e) => setTeamForm({ ...teamForm, description: e.target.value })} style={inputStyle} /></div>
            {common}
          </form>
        );
      case 'employees':
        return (
          <form onSubmit={handleEmpSubmit} style={{ background: 'white', padding: '1.5rem', borderRadius: '8px', marginBottom: '1.5rem', boxShadow: '0 1px 4px rgba(0,0,0,0.08)', display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '1rem' }}>
            <h2 style={{ gridColumn: '1 / -1', fontSize: '1rem', color: '#333', margin: 0 }}>{editing ? `Modifier ${editing}` : 'Nouvel employé'}</h2>
            <div><label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>User ID *</label><input value={empForm.user_id} onChange={(e) => setEmpForm({ ...empForm, user_id: e.target.value })} required style={inputStyle} placeholder="UUID de l'utilisateur" /></div>
            <div><label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Équipe *</label><select value={empForm.team_id} onChange={(e) => setEmpForm({ ...empForm, team_id: e.target.value })} required style={inputStyle}>{teams.map((t) => <option key={t.id} value={t.id}>{t.name}</option>)}</select></div>
            <div><label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Poste</label><input value={empForm.position} onChange={(e) => setEmpForm({ ...empForm, position: e.target.value })} style={inputStyle} /></div>
            <div><label style={{ display: 'block', marginBottom: '0.25rem', fontSize: '0.8125rem', fontWeight: 500 }}>Date d'embauche *</label><input type="date" value={empForm.hire_date} onChange={(e) => setEmpForm({ ...empForm, hire_date: e.target.value })} required style={inputStyle} /></div>
            {common}
          </form>
        );
    }
  };

  const renderTable = () => {
    switch (activeTab) {
      case 'companies':
        return (
          <table style={{ width: '100%', borderCollapse: 'collapse' }}>
            <thead><tr><th style={thStyle}>Nom</th><th style={thStyle}>Domaine</th><th style={thStyle}>Créé le</th><th style={thStyle}></th></tr></thead>
            <tbody>
              {companies.map((c) => (
                <tr key={c.id} style={{ borderBottom: '1px solid #f3f4f6' }}>
                  <td style={{ padding: '0.75rem' }}>{c.name}</td>
                  <td style={{ padding: '0.75rem', color: '#6b7280' }}>{c.domain || '—'}</td>
                  <td style={{ padding: '0.75rem', fontSize: '0.8125rem', color: '#6b7280' }}>{new Date(c.created_at).toLocaleDateString('fr-FR')}</td>
                  <td style={{ padding: '0.75rem', textAlign: 'right' }}>
                    <button onClick={() => { setEditing(c.id); setShowForm(true); }} style={{ marginRight: '0.25rem', padding: '0.25rem 0.5rem', backgroundColor: '#f3f4f6', border: 'none', borderRadius: '4px', cursor: 'pointer', fontSize: '0.75rem' }}>Modifier</button>
                    <button onClick={() => handleCompanyDelete(c.id)} style={{ padding: '0.25rem 0.5rem', backgroundColor: '#fee2e2', color: '#991b1b', border: 'none', borderRadius: '4px', cursor: 'pointer', fontSize: '0.75rem' }}>Suppr.</button>
                  </td>
                </tr>
              ))}
              {companies.length === 0 && <tr><td colSpan={4} style={{ padding: '1.5rem', textAlign: 'center', color: '#6b7280' }}>Aucune société</td></tr>}
            </tbody>
          </table>
        );
      case 'departments':
        return (
          <table style={{ width: '100%', borderCollapse: 'collapse' }}>
            <thead><tr><th style={thStyle}>Nom</th><th style={thStyle}>Société</th><th style={thStyle}>Description</th><th style={thStyle}>Créé le</th><th style={thStyle}></th></tr></thead>
            <tbody>
              {departments.map((d) => (
                <tr key={d.id} style={{ borderBottom: '1px solid #f3f4f6' }}>
                  <td style={{ padding: '0.75rem' }}>{d.name}</td>
                  <td style={{ padding: '0.75rem', color: '#6b7280' }}>{companies.find((c) => c.id === d.company_id)?.name || '—'}</td>
                  <td style={{ padding: '0.75rem', color: '#6b7280' }}>{d.description || '—'}</td>
                  <td style={{ padding: '0.75rem', fontSize: '0.8125rem', color: '#6b7280' }}>{new Date(d.created_at).toLocaleDateString('fr-FR')}</td>
                  <td style={{ padding: '0.75rem', textAlign: 'right' }}>
                    <button onClick={() => { setEditing(d.id); setShowForm(true); }} style={{ marginRight: '0.25rem', padding: '0.25rem 0.5rem', backgroundColor: '#f3f4f6', border: 'none', borderRadius: '4px', cursor: 'pointer', fontSize: '0.75rem' }}>Modifier</button>
                    <button onClick={() => handleDeptDelete(d.id)} style={{ padding: '0.25rem 0.5rem', backgroundColor: '#fee2e2', color: '#991b1b', border: 'none', borderRadius: '4px', cursor: 'pointer', fontSize: '0.75rem' }}>Suppr.</button>
                  </td>
                </tr>
              ))}
              {departments.length === 0 && <tr><td colSpan={5} style={{ padding: '1.5rem', textAlign: 'center', color: '#6b7280' }}>Aucun département</td></tr>}
            </tbody>
          </table>
        );
      case 'teams':
        return (
          <table style={{ width: '100%', borderCollapse: 'collapse' }}>
            <thead><tr><th style={thStyle}>Nom</th><th style={thStyle}>Département</th><th style={thStyle}>Description</th><th style={thStyle}>Créé le</th><th style={thStyle}></th></tr></thead>
            <tbody>
              {teams.map((t) => (
                <tr key={t.id} style={{ borderBottom: '1px solid #f3f4f6' }}>
                  <td style={{ padding: '0.75rem' }}>{t.name}</td>
                  <td style={{ padding: '0.75rem', color: '#6b7280' }}>{departments.find((d) => d.id === t.department_id)?.name || '—'}</td>
                  <td style={{ padding: '0.75rem', color: '#6b7280' }}>{t.description || '—'}</td>
                  <td style={{ padding: '0.75rem', fontSize: '0.8125rem', color: '#6b7280' }}>{new Date(t.created_at).toLocaleDateString('fr-FR')}</td>
                  <td style={{ padding: '0.75rem', textAlign: 'right' }}>
                    <button onClick={() => { setEditing(t.id); setShowForm(true); }} style={{ marginRight: '0.25rem', padding: '0.25rem 0.5rem', backgroundColor: '#f3f4f6', border: 'none', borderRadius: '4px', cursor: 'pointer', fontSize: '0.75rem' }}>Modifier</button>
                    <button onClick={() => handleTeamDelete(t.id)} style={{ padding: '0.25rem 0.5rem', backgroundColor: '#fee2e2', color: '#991b1b', border: 'none', borderRadius: '4px', cursor: 'pointer', fontSize: '0.75rem' }}>Suppr.</button>
                  </td>
                </tr>
              ))}
              {teams.length === 0 && <tr><td colSpan={5} style={{ padding: '1.5rem', textAlign: 'center', color: '#6b7280' }}>Aucune équipe</td></tr>}
            </tbody>
          </table>
        );
      case 'employees':
        return (
          <table style={{ width: '100%', borderCollapse: 'collapse' }}>
            <thead><tr><th style={thStyle}>User ID</th><th style={thStyle}>Poste</th><th style={thStyle}>Équipe</th><th style={thStyle}>Embauche</th><th style={thStyle}></th></tr></thead>
            <tbody>
              {employees.map((e) => (
                <tr key={e.id} style={{ borderBottom: '1px solid #f3f4f6' }}>
                  <td style={{ padding: '0.75rem', fontFamily: 'monospace', fontSize: '0.8125rem' }}>{e.user_id}</td>
                  <td style={{ padding: '0.75rem' }}>{e.position || '—'}</td>
                  <td style={{ padding: '0.75rem', color: '#6b7280' }}>{teams.find((t) => t.id === e.team_id)?.name || '—'}</td>
                  <td style={{ padding: '0.75rem', fontSize: '0.8125rem', color: '#6b7280' }}>{new Date(e.hire_date).toLocaleDateString('fr-FR')}</td>
                  <td style={{ padding: '0.75rem', textAlign: 'right' }}>
                    <button onClick={() => { setEditing(e.id); setShowForm(true); }} style={{ marginRight: '0.25rem', padding: '0.25rem 0.5rem', backgroundColor: '#f3f4f6', border: 'none', borderRadius: '4px', cursor: 'pointer', fontSize: '0.75rem' }}>Modifier</button>
                    <button onClick={() => handleEmpDelete(e.id)} style={{ padding: '0.25rem 0.5rem', backgroundColor: '#fee2e2', color: '#991b1b', border: 'none', borderRadius: '4px', cursor: 'pointer', fontSize: '0.75rem' }}>Suppr.</button>
                  </td>
                </tr>
              ))}
              {employees.length === 0 && <tr><td colSpan={5} style={{ padding: '1.5rem', textAlign: 'center', color: '#6b7280' }}>Aucun employé</td></tr>}
            </tbody>
          </table>
        );
    }
  };

  return (
    <div>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '1.5rem' }}>
        <h1 style={{ color: '#333' }}>Organisation</h1>
        <button
          onClick={() => (editing ? reset() : setShowForm(true))}
          style={{ padding: '0.5rem 1rem', backgroundColor: '#0066cc', color: 'white', border: 'none', borderRadius: '4px', cursor: 'pointer' }}
        >
          {editing ? 'Annuler' : `+ Nouveau ${tabs.find((t) => t.id === activeTab)?.label?.slice(0, -1) || ''}`}
        </button>
      </div>

      {error && <div style={{ backgroundColor: '#fee', color: '#c00', padding: '0.75rem', borderRadius: '4px', marginBottom: '1rem' }}>{error}</div>}

      <div style={{ display: 'flex', gap: '0.25rem', marginBottom: '1rem', borderBottom: '1px solid #e5e7eb' }}>
        {tabs.map((t) => (
          <button
            key={t.id}
            onClick={() => { setActiveTab(t.id); reset(); }}
            style={{
              padding: '0.5rem 1rem',
              border: 'none',
              background: 'transparent',
              borderBottom: activeTab === t.id ? '2px solid #0066cc' : '2px solid transparent',
              color: activeTab === t.id ? '#0066cc' : '#6b7280',
              fontWeight: activeTab === t.id ? 600 : 400,
              cursor: 'pointer',
            }}
          >
            {t.label}
          </button>
        ))}
      </div>

      {renderForm()}
      <div style={{ background: 'white', borderRadius: '8px', boxShadow: '0 1px 4px rgba(0,0,0,0.08)', overflow: 'hidden' }}>
        {renderTable()}
      </div>
    </div>
  );
}