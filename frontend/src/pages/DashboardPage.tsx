import { useState, useEffect } from 'react';
import { Link } from 'react-router-dom';
import { api, Repository, User } from '../api/client';

interface Props {
  user: User;
}

export default function DashboardPage({ user }: Props) {
  const [repos, setRepos] = useState<Repository[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    api.listRepos().then((res) => {
      if (res.success && res.data) setRepos(res.data);
      setLoading(false);
    });
  }, []);

  const formatDate = (d: string) => {
    const date = new Date(d + 'Z');
    return date.toLocaleDateString('ko-KR', { year: 'numeric', month: 'short', day: 'numeric' });
  };

  return (
    <div className="container">
      <div className="page-header">
        <h1>Repositories</h1>
        <Link to="/new" className="btn btn-primary">+ New Repository</Link>
      </div>
      {loading ? (
        <div className="spinner">Loading...</div>
      ) : repos.length === 0 ? (
        <div className="empty-state">
          <p>No repositories yet</p>
          <Link to="/new" className="btn btn-primary">Create your first repository</Link>
        </div>
      ) : (
        <div className="card">
          <ul className="repo-list">
            {repos.map((repo) => (
              <li key={repo.id} className="repo-item">
                <div>
                  <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                    <Link to={`/${repo.owner_name}/${repo.name}`} className="repo-name">
                      {repo.owner_name}/{repo.name}
                    </Link>
                    {repo.is_private && <span className="badge badge-private">Private</span>}
                  </div>
                  {repo.description && <div className="repo-desc">{repo.description}</div>}
                  <div className="repo-meta">
                    <span>{formatDate(repo.updated_at)}</span>
                  </div>
                </div>
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}
