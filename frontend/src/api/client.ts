const API_BASE = '/api';

interface ApiResponse<T> {
  success: boolean;
  data: T | null;
  message: string | null;
}

async function request<T>(
  path: string,
  options: RequestInit = {}
): Promise<ApiResponse<T>> {
  const token = localStorage.getItem('token');
  const headers: Record<string, string> = {
    'Content-Type': 'application/json',
    ...(options.headers as Record<string, string> || {}),
  };
  if (token) {
    headers['Authorization'] = `Bearer ${token}`;
  }

  const res = await fetch(`${API_BASE}${path}`, {
    ...options,
    headers,
  });

  const json = await res.json();
  if (!res.ok && !json.message) {
    throw new Error(`HTTP ${res.status}`);
  }
  return json;
}

export const api = {
  // Auth
  register: (username: string, email: string, password: string) =>
    request<{ token: string; user: User }>('/auth/register', {
      method: 'POST',
      body: JSON.stringify({ username, email, password }),
    }),

  login: (username: string, password: string) =>
    request<{ token: string; user: User }>('/auth/login', {
      method: 'POST',
      body: JSON.stringify({ username, password }),
    }),

  me: () => request<User>('/auth/me'),

  // Repos
  listRepos: () => request<Repository[]>('/repos'),

  createRepo: (name: string, description: string, is_private: boolean) =>
    request<Repository>('/repos', {
      method: 'POST',
      body: JSON.stringify({ name, description, is_private }),
    }),

  getRepo: (owner: string, name: string) =>
    request<Repository>(`/repos/${owner}/${name}`),

  getOwnerPage: (owner: string) =>
    request<OwnerPageData>(`/repos/${owner}`),

  deleteRepo: (owner: string, name: string) =>
    request<string>(`/repos/${owner}/${name}`, { method: 'DELETE' }),

  // Git
  listCommits: (owner: string, name: string, branch?: string, page?: number) =>
    request<CommitInfo[]>(`/git/${owner}/${name}/commits?branch=${branch || 'main'}&page=${page || 1}`),

  getCommit: (owner: string, name: string, oid: string) =>
    request<CommitInfo>(`/git/${owner}/${name}/commits/${oid}`),

  // New: fetch detailed information about a specific commit, including changed files
  getCommitDetails: (owner: string, name: string, oid: string) =>
    request<CommitDetail>(`/git/${owner}/${name}/commits/${oid}/details`),

  listTree: (owner: string, name: string, path?: string, branch?: string) =>
    request<TreeEntry[]>(`/git/${owner}/${name}/tree${path ? '/' + path : ''}?branch=${branch || 'main'}`),

  getBlob: (owner: string, name: string, path: string, branch?: string) =>
    request<FileContent>(`/git/${owner}/${name}/blob/${path}?branch=${branch || 'main'}`),

  listBranches: (owner: string, name: string) =>
    request<BranchInfo[]>(`/git/${owner}/${name}/branches`),

  // Admin
  getStats: () => request<StatsResponse>('/admin/stats'),
  listUsers: () => request<User[]>('/admin/users'),
  updateUser: (id: string, data: { is_admin?: boolean; is_active?: boolean }) =>
    request<string>(`/admin/users/${id}`, {
      method: 'PUT',
      body: JSON.stringify(data),
    }),
  deleteUser: (id: string) =>
    request<string>(`/admin/users/${id}`, { method: 'DELETE' }),
  listAllRepos: () => request<Repository[]>('/admin/repos'),
  deleteRepoAdmin: (id: string) =>
    request<string>(`/admin/repos/${id}`, { method: 'DELETE' }),
};

// Types
export interface User {
  id: string;
  username: string;
  email: string;
  is_admin: boolean;
  is_active: boolean;
  created_at: string;
}

export interface PublicUser {
  id: string;
  username: string;
  is_admin: boolean;
  is_active: boolean;
  created_at: string;
}

export interface Repository {
  id: string;
  name: string;
  description: string;
  owner_id: string;
  owner_name: string;
  is_private: boolean;
  created_at: string;
  updated_at: string;
}

export interface OwnerPageData {
  user: PublicUser;
  repositories: Repository[];
}

export interface CommitInfo {
  id: string;
  short_id: string;
  message: string;
  author_name: string;
  author_email: string;
  committer_name: string;
  committer_email: string;
  timestamp: number;
  date: string;
}

// Detailed information for a commit, including changed files
export interface CommitDetail {
  id: string;
  short_id: string;
  message: string;
  author_name: string;
  author_email: string;
  committer_name: string;
  committer_email: string;
  timestamp: number;
  date: string;
  changes: Array<{
    path: string;
    previous_path?: string | null;
    status: string;
    is_binary?: boolean;
    content?: string;
    previous_content?: string;
    size?: number;
    previous_size?: number;
  }>;
}

export interface TreeEntry {
  name: string;
  entry_type: string;
  id: string;
  size: number | null;
}

export interface FileContent {
  name: string;
  content: string;
  size: number;
  is_binary: boolean;
}

export interface BranchInfo {
  name: string;
  is_head: boolean;
  commit_id: string;
}

export interface StatsResponse {
  total_users: number;
  total_repos: number;
  active_users: number;
}
