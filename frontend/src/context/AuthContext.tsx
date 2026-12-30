import { createContext, useContext, useState, useEffect, ReactNode, useCallback } from 'react';
import { UserInfo } from '@/types/api';
import { authApi } from '@/services/api';

interface AuthContextType {
  user: UserInfo | null;
  accessToken: string | null;
  isLoading: boolean;
  login: (email: string, password: string) => Promise<void>;
  logout: () => Promise<void>;
  refreshToken: () => Promise<void>;
  isAuthenticated: boolean;
}
const AuthContext = createContext<AuthContextType | undefined>(undefined);

export function AuthProvider({ children }: { children: ReactNode }) {
  const [user, setUser] = useState<UserInfo | null>(null);
  const [accessToken, setAccessToken] = useState<string | null>(null);
  const [isLoading, setIsLoading] = useState(true);

  const clearSession = useCallback(() => {
    setAccessToken(null);
    setUser(null);
    localStorage.removeItem('access_token');
    localStorage.removeItem('refresh_token');
    localStorage.removeItem('user');
  }, []);

  const refreshToken = useCallback(async () => {
    const storedRefreshToken = localStorage.getItem('refresh_token');
    if (!storedRefreshToken) {
      clearSession();
      throw new Error('Session expirée. Veuillez vous reconnecter.');
    }
    try {
      const response = await authApi.refresh(storedRefreshToken);
      setAccessToken(response.access_token);
      localStorage.setItem('access_token', response.access_token);
      if (response.refresh_token) {
        localStorage.setItem('refresh_token', response.refresh_token);
      }
    } catch (error) {
      clearSession();
      throw error;
    }
  }, [clearSession]);

  useEffect(() => {
    let active = true;
    const restore = async () => {
      const storedUser = localStorage.getItem('user');
      const storedRefreshToken = localStorage.getItem('refresh_token');
      if (storedUser && storedRefreshToken) {
        try {
          const response = await authApi.refresh(storedRefreshToken);
          if (active) {
            setUser(JSON.parse(storedUser) as UserInfo);
            setAccessToken(response.access_token);
            localStorage.setItem('access_token', response.access_token);
            if (response.refresh_token) {
              localStorage.setItem('refresh_token', response.refresh_token);
            }
          }
        } catch {
          if (active) clearSession();
        }
      } else {
        clearSession();
      }
      if (active) setIsLoading(false);
    };
    void restore();
    return () => { active = false; };
  }, [clearSession]);

  const login = useCallback(async (email: string, password: string) => {
    const response = await authApi.login(email, password);
    setAccessToken(response.access_token);
    setUser(response.user);
    localStorage.setItem('access_token', response.access_token);
    localStorage.setItem('refresh_token', response.refresh_token);
    localStorage.setItem('user', JSON.stringify(response.user));
  }, []);

  const logout = useCallback(async () => {
    try { await authApi.logout(); } catch { /* Session is still cleared locally. */ }
    clearSession();
  }, [clearSession]);

  return (
    <AuthContext.Provider value={{ user, accessToken, isLoading, login, logout, refreshToken, isAuthenticated: !!accessToken }}>
      {children}
    </AuthContext.Provider>
  );
}
export function useAuth() {
  const context = useContext(AuthContext);
  if (context === undefined) throw new Error('useAuth must be used within an AuthProvider');
  return context;
}
