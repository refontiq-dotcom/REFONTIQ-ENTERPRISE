// API Client Service

const API_BASE = '/api/v1';

interface FetchOptions extends RequestInit {
  params?: Record<string, string | number>;
}

async function fetchApi<T>(endpoint: string, options: FetchOptions = {}): Promise<T> {
  const { params, headers, ...restOptions } = options;

  const url = new URL(`${API_BASE}${endpoint}`, window.location.origin);
  if (params) {
    Object.entries(params).forEach(([key, value]) => {
      url.searchParams.append(key, String(value));
    });
  }

  const token = localStorage.getItem('access_token');

  const defaultHeaders: HeadersInit = {
    'Content-Type': 'application/json',
    ...(token ? { Authorization: `Bearer ${token}` } : {}),
    ...headers,
  };

  const response = await fetch(url.toString(), {
    ...restOptions,
    headers: defaultHeaders,
  });

  if (!response.ok) {
    const error = await response.json().catch(() => ({ error: { message: 'Erreur inconnue' } }));
    throw new Error(error.error?.message || `HTTP ${response.status}`);
  }

  if (response.status === 204) {
    return undefined as T;
  }

  return response.json();
}

// Auth API
export const authApi = {
  login: (email: string, password: string) =>
    fetchApi<import('@/types/api').LoginResponse>('/auth/login', {
      method: 'POST',
      body: JSON.stringify({ email, password }),
    }),

  logout: () =>
    fetchApi<void>('/auth/logout', { method: 'POST' }),

  refresh: (refreshToken: string) =>
    fetchApi<import('@/types/api').RefreshResponse>('/auth/refresh', {
      method: 'POST',
      body: JSON.stringify({ refresh_token: refreshToken }),
    }),
};

// Health API
export const healthApi = {
  check: () => fetchApi<import('@/types/api').HealthResponse>('/health'),
};

// Access Control API
export const permissionsApi = {
  list: (params?: { module?: string; limit?: number; offset?: number }) =>
    fetchApi<import('@/types/api').Permission[]>('/permissions', { params }),

  get: (id: string) =>
    fetchApi<import('@/types/api').Permission>(`/permissions/${id}`),

  create: (data: import('@/types/api').CreatePermissionRequest) =>
    fetchApi<import('@/types/api').Permission>('/permissions', {
      method: 'POST',
      body: JSON.stringify(data),
    }),

  update: (id: string, data: import('@/types/api').UpdatePermissionRequest) =>
    fetchApi<import('@/types/api').Permission>(`/permissions/${id}`, {
      method: 'PUT',
      body: JSON.stringify(data),
    }),

  delete: (id: string) =>
    fetchApi<void>(`/permissions/${id}`, { method: 'DELETE' }),
};

export const rolesApi = {
  list: (params?: { limit?: number; offset?: number }) =>
    fetchApi<import('@/types/api').Role[]>('/roles', { params }),

  get: (id: string) =>
    fetchApi<import('@/types/api').Role>(`/roles/${id}`),

  create: (data: import('@/types/api').CreateRoleRequest) =>
    fetchApi<import('@/types/api').Role>('/roles', {
      method: 'POST',
      body: JSON.stringify(data),
    }),

  update: (id: string, data: import('@/types/api').UpdateRoleRequest) =>
    fetchApi<import('@/types/api').Role>(`/roles/${id}`, {
      method: 'PUT',
      body: JSON.stringify(data),
    }),

  delete: (id: string) =>
    fetchApi<void>(`/roles/${id}`, { method: 'DELETE' }),

  getPermissions: (id: string) =>
    fetchApi<import('@/types/api').Permission[]>(`/roles/${id}/permissions`),

  setPermissions: (id: string, data: import('@/types/api').SetRolePermissionsRequest) =>
    fetchApi<import('@/types/api').Permission[]>(`/roles/${id}/permissions`, {
      method: 'PUT',
      body: JSON.stringify(data),
    }),
};

export const usersApi = {
  list: (params?: { limit?: number; offset?: number }) =>
    fetchApi<import('@/types/api').User[]>('/users', { params }),

  get: (id: string) =>
    fetchApi<import('@/types/api').User>(`/users/${id}`),

  create: (data: import('@/types/api').CreateUserRequest) =>
    fetchApi<import('@/types/api').User>('/users', {
      method: 'POST',
      body: JSON.stringify(data),
    }),

  update: (id: string, data: import('@/types/api').UpdateUserRequest) =>
    fetchApi<import('@/types/api').User>(`/users/${id}`, {
      method: 'PUT',
      body: JSON.stringify(data),
    }),

  delete: (id: string) =>
    fetchApi<void>(`/users/${id}`, { method: 'DELETE' }),

  getRoles: (userId: string) =>
    fetchApi<import('@/types/api').Role[]>(`/users/${userId}/roles`),

  setRoles: (userId: string, data: import('@/types/api').SetUserRolesRequest) =>
    fetchApi<import('@/types/api').Role[]>(`/users/${userId}/roles`, {
      method: 'PUT',
      body: JSON.stringify(data),
    }),

  getPermissions: (userId: string) =>
    fetchApi<import('@/types/api').Permission[]>(`/users/${userId}/permissions`),

  checkPermission: (userId: string, permissionCode: string) =>
    fetchApi<{ has_permission: boolean }>(`/users/${userId}/permissions/check/${permissionCode}`),
};

// Organization API
export const companiesApi = {
  list: (params?: { limit?: number; offset?: number }) =>
    fetchApi<import('@/types/api').Company[]>('/companies', { params }),

  get: (id: string) =>
    fetchApi<import('@/types/api').Company>(`/companies/${id}`),

  create: (data: import('@/types/api').CreateCompanyRequest) =>
    fetchApi<import('@/types/api').Company>('/companies', {
      method: 'POST',
      body: JSON.stringify(data),
    }),

  update: (id: string, data: import('@/types/api').UpdateCompanyRequest) =>
    fetchApi<import('@/types/api').Company>(`/companies/${id}`, {
      method: 'PUT',
      body: JSON.stringify(data),
    }),

  delete: (id: string) =>
    fetchApi<void>(`/companies/${id}`, { method: 'DELETE' }),

  listDepartments: (companyId: string, params?: { limit?: number; offset?: number }) =>
    fetchApi<import('@/types/api').Department[]>(`/companies/${companyId}/departments`, { params }),

  createDepartment: (companyId: string, data: import('@/types/api').CreateDepartmentRequest) =>
    fetchApi<import('@/types/api').Department>(`/companies/${companyId}/departments`, {
      method: 'POST',
      body: JSON.stringify(data),
    }),
};

export const departmentsApi = {
  get: (id: string) =>
    fetchApi<import('@/types/api').Department>(`/departments/${id}`),

  update: (id: string, data: import('@/types/api').UpdateDepartmentRequest) =>
    fetchApi<import('@/types/api').Department>(`/departments/${id}`, {
      method: 'PUT',
      body: JSON.stringify(data),
    }),

  delete: (id: string) =>
    fetchApi<void>(`/departments/${id}`, { method: 'DELETE' }),

  listTeams: (departmentId: string, params?: { limit?: number; offset?: number }) =>
    fetchApi<import('@/types/api').Team[]>(`/departments/${departmentId}/teams`, { params }),

  createTeam: (departmentId: string, data: import('@/types/api').CreateTeamRequest) =>
    fetchApi<import('@/types/api').Team>(`/departments/${departmentId}/teams`, {
      method: 'POST',
      body: JSON.stringify(data),
    }),
};

export const teamsApi = {
  get: (id: string) =>
    fetchApi<import('@/types/api').Team>(`/teams/${id}`),

  update: (id: string, data: import('@/types/api').UpdateTeamRequest) =>
    fetchApi<import('@/types/api').Team>(`/teams/${id}`, {
      method: 'PUT',
      body: JSON.stringify(data),
    }),

  delete: (id: string) =>
    fetchApi<void>(`/teams/${id}`, { method: 'DELETE' }),

  listEmployees: (teamId: string, params?: { limit?: number; offset?: number }) =>
    fetchApi<import('@/types/api').Employee[]>(`/teams/${teamId}/employees`, { params }),

  createEmployee: (teamId: string, data: import('@/types/api').CreateEmployeeRequest) =>
    fetchApi<import('@/types/api').Employee>(`/teams/${teamId}/employees`, {
      method: 'POST',
      body: JSON.stringify(data),
    }),
};

export const employeesApi = {
  get: (id: string) =>
    fetchApi<import('@/types/api').Employee>(`/employees/${id}`),

  getByUser: (userId: string) =>
    fetchApi<import('@/types/api').Employee>(`/users/${userId}/employee`),

  update: (id: string, data: import('@/types/api').UpdateEmployeeRequest) =>
    fetchApi<import('@/types/api').Employee>(`/employees/${id}`, {
      method: 'PUT',
      body: JSON.stringify(data),
    }),

  delete: (id: string) =>
    fetchApi<void>(`/employees/${id}`, { method: 'DELETE' }),
};

// Admin API
export const adminApi = {
  getStats: () =>
    fetchApi<import('@/types/api').AdminStats>('/admin/stats'),
};