// API Types matching backend

export interface HealthResponse {
  service: string;
  status: string;
  database: string;
  version: string;
}

export interface LoginRequest {
  email: string;
  password: string;
}

export interface LoginResponse {
  access_token: string;
  token_type: string;
  expires_in: number;
  user: UserInfo;
}

export interface UserInfo {
  id: string;
  email: string;
  first_name: string | null;
  last_name: string | null;
  full_name: string | null;
  status: string;
}

export interface RefreshRequest {
  refresh_token: string;
}

export interface RefreshResponse {
  access_token: string;
  token_type: string;
  expires_in: number;
}

// Access Control Types
export interface Permission {
  id: string;
  code: string;
  description: string;
  module: string;
  action: string;
  created_at: string;
}

export interface Role {
  id: string;
  name: string;
  description: string;
  created_at: string;
}

export interface CreatePermissionRequest {
  code: string;
  description: string;
  module: string;
  action: string;
}

export interface UpdatePermissionRequest {
  description: string;
}

export interface CreateRoleRequest {
  name: string;
  description: string;
}

export interface UpdateRoleRequest {
  name: string;
  description: string;
}

export interface SetRolePermissionsRequest {
  permission_ids: string[];
}

export interface SetUserRolesRequest {
  role_ids: string[];
}

// Organization Types
export interface Company {
  id: string;
  name: string;
  domain: string | null;
  created_at: string;
  updated_at: string;
}

export interface Department {
  id: string;
  company_id: string;
  name: string;
  description: string | null;
  created_at: string;
  updated_at: string;
}

export interface Team {
  id: string;
  department_id: string;
  name: string;
  description: string | null;
  created_at: string;
  updated_at: string;
}

export interface Employee {
  id: string;
  user_id: string;
  team_id: string;
  position: string | null;
  hire_date: string;
  created_at: string;
  updated_at: string;
}

export interface CreateCompanyRequest {
  name: string;
  domain?: string;
}

export interface UpdateCompanyRequest {
  name: string;
  domain?: string;
}

export interface CreateDepartmentRequest {
  name: string;
  description?: string;
}

export interface UpdateDepartmentRequest {
  name: string;
  description?: string;
}

export interface CreateTeamRequest {
  name: string;
  description?: string;
}

export interface UpdateTeamRequest {
  name: string;
  description?: string;
}

export interface CreateEmployeeRequest {
  user_id: string;
  team_id: string;
  position?: string;
  hire_date: string;
}

export interface UpdateEmployeeRequest {
  position?: string;
  team_id?: string;
}

// User management types
export interface User {
  id: string;
  email: string;
  first_name: string | null;
  last_name: string | null;
  full_name: string | null;
  team_id: string | null;
  status: 'active' | 'inactive' | 'pending' | 'suspended';
  created_at: string;
  updated_at: string;
}

export interface CreateUserRequest {
  email: string;
  password: string;
  first_name?: string;
  last_name?: string;
  team_id?: string;
}

export interface UpdateUserRequest {
  first_name?: string;
  last_name?: string;
  team_id?: string;
  status?: 'active' | 'inactive' | 'pending' | 'suspended';
}

// AdminStats
export interface AdminStats {
  users: number;
  companies: number;
  departments: number;
  teams: number;
  employees: number;
  roles: number;
  permissions: number;
}