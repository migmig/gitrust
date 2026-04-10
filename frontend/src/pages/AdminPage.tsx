import { useState, useEffect } from 'react';
import { api, User, Repository, StatsResponse } from '../api/client';

export default function AdminPage() {
  const [tab, setTab] = useState<'overview' | 'users' | 'repos'>('overview');
  const [stats, setStats] = useState<StatsResponse | null>(null);
  const [users, setUsers] = useState<User[]>([]);
  const [repos, setRepos] = useState<Repository[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    loadData();
  }, []);

  const loadData = async () => {
    setLoading(true);
    const [statsRes, usersRes, reposRes] = await Promise.all([
      api.getStats(),
      api.listUsers(),
      api.listAllRepos(),
    ]);
    if (statsRes.success && statsRes.data) setStats(statsRes.data);
    if (usersRes.success && usersRes.data) setUsers(usersRes.data);
    if (reposRes.success && reposRes.data) setRepos(reposRes.data);
    setLoading(false);
  };

  const toggleAdmin = async (userId: string, current: boolean) => {
    await api.updateUser(userId, { is_admin: !current });
    loadData();
  };

  const toggleActive = async (userId: string, current: boolean) => {
    await api.updateUser(userId, { is_active: !current });
    loadData();
  };

  const handleDeleteUser = async (userId: string, username: string) => {
    if (!confirm(`Delete user "${username}" and all their repositories?`)) return;
    await api.deleteUser(userId);
    loadData();
  };

  const handleDeleteRepo = async (repoId: string, name: string) => {
    if (!confirm(`Delete repository "${name}"?`)) return;
    await api.deleteRepoAdmin(repoId);
    loadData();
  };

  const formatDate = (d: string) => {
    const date = new Date(d + 'Z');
    return date.toLocaleDateString('ko-KR', { year: 'numeric', month: 'short', day: 'numeric' });
  };

  if (loading) return <div className="spinner">Loading...</div>;

  return (
    <div className="container" style={{ paddingTop: 24 }}>
      <h1 style={{ fontSize: 24, fontWeight: 600, marginBottom: 24 }}>Administration</h1>

      <div className="tabs">
        <button className={`tab ${tab === 'overview' ? 'active' : ''}`} onClick={() => setTab('overview')}>Overview</button>
        <button className={`tab ${tab === 'users' ? 'active' : ''}`} onClick={() => setTab('users')}>Users ({users.length})</button>
        <button className={`tab ${tab === 'repos' ? 'active' : ''}`} onClick={() => setTab('repos')}>Repositories ({repos.length})</button>
      </div>

      {tab === 'overview' && stats && (
        <div className="stats-grid">
          <div className="stat-card">
            <div className="stat-value">{stats.total_users}</div>
            <div className="stat-label">Total Users</div>
          </div>
          <div className="stat-card">
            <div className="stat-value">{stats.active_users}</div>
            <div className="stat-label">Active Users</div>
          </div>
          <div className="stat-card">
            <div className="stat-value">{stats.total_repos}</div>
            <div className="stat-label">Repositories</div>
          </div>
        </div>
      )}

      {tab === 'users' && (
        <div className="card">
          <div className="table-wrap">
            <table>
              <thead>
                <tr>
                  <th>Username</th>
                  <th>Email</th>
                  <th>Role</th>
                  <th>Status</th>
                  <th>Created</th>
                  <th>Actions</th>
                </tr>
              </thead>
              <tbody>
                {users.map((u) => (
                  <tr key={u.id}>
                    <td style={{ fontWeight: 600 }}>{u.username}</td>
                    <td style={{ color: 'var(--text-secondary)' }}>{u.email}</td>
                    <td>
                      {u.is_admin ? <span className="badge badge-admin">Admin</span> : <span className="badge">User</span>}
                    </td>
                    <td>
                      <span style={{ color: u.is_active ? 'var(--green)' : 'var(--red)' }}>
                        {u.is_active ? 'Active' : 'Disabled'}
                      </span>
                    </td>
                    <td style={{ color: 'var(--text-muted)' }}>{formatDate(u.created_at)}</td>
                    <td>
                      <div style={{ display: 'flex', gap: 4 }}>
                        <button className="btn btn-sm" onClick={() => toggleAdmin(u.id, u.is_admin)}>
                          {u.is_admin ? 'Revoke Admin' : 'Make Admin'}
                        </button>
                        <button className="btn btn-sm" onClick={() => toggleActive(u.id, u.is_active)}>
                          {u.is_active ? 'Disable' : 'Enable'}
                        </button>
                        <button className="btn btn-danger btn-sm" onClick={() => handleDeleteUser(u.id, u.username)}>
                          Delete
                        </button>
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}

      {tab === 'repos' && (
        <div className="card">
          <div className="table-wrap">
            <table>
              <thead>
                <tr>
                  <th>Repository</th>
                  <th>Owner</th>
                  <th>Visibility</th>
                  <th>Created</th>
                  <th>Actions</th>
                </tr>
              </thead>
              <tbody>
                {repos.map((r) => (
                  <tr key={r.id}>
                    <td><a href={`/${r.owner_name}/${r.name}`} style={{ fontWeight: 600 }}>{r.name}</a></td>
                    <td style={{ color: 'var(--text-secondary)' }}>{r.owner_name}</td>
                    <td>
                      {r.is_private ? <span className="badge badge-private">Private</span> : <span className="badge">Public</span>}
                    </td>
                    <td style={{ color: 'var(--text-muted)' }}>{formatDate(r.created_at)}</td>
                    <td>
                      <button className="btn btn-danger btn-sm" onClick={() => handleDeleteRepo(r.id, r.name)}>
                        Delete
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}
    </div>
  );
}
