import { useEffect, useState } from 'react';
import { Link, useParams } from 'react-router-dom';
import { api, OwnerPageData, User } from '../api/client';

interface Props {
  currentUser: User | null;
}

export default function UserPage({ currentUser }: Props) {
  const { owner } = useParams();
  const [data, setData] = useState<OwnerPageData | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!owner) return;

    setLoading(true);
    setError(null);
    setData(null);

    api.getOwnerPage(owner)
      .then((res) => {
        if (res.success && res.data) {
          setData(res.data);
        } else {
          setError(res.message || 'Failed to load user page');
        }
      })
      .catch(() => setError('Failed to load user page'))
      .finally(() => setLoading(false));
  }, [owner]);

  const formatDate = (d: string) => {
    const date = new Date(d + 'Z');
    return date.toLocaleDateString('ko-KR', { year: 'numeric', month: 'short', day: 'numeric' });
  };

  if (loading) {
    return <div className="spinner">Loading...</div>;
  }

  if (error || !data) {
    return (
      <div className="container">
        <div className="page-header">
          <h1>User not found</h1>
        </div>
        <div className="card" style={{ padding: 16, color: 'var(--text-muted)' }}>
          {error || 'User page is unavailable.'}
        </div>
      </div>
    );
  }

  const isOwner = currentUser?.id === data.user.id;

  return (
    <div className="container">
      <div className="page-header" style={{ alignItems: 'flex-start', gap: 16 }}>
        <div>
          <h1>{data.user.username}</h1>
          <div className="repo-meta" style={{ marginTop: 8 }}>
            <span>Joined {formatDate(data.user.created_at)}</span>
            {data.user.is_admin && <span className="badge badge-admin">Admin</span>}
            {!data.user.is_active && <span className="badge badge-private">Inactive</span>}
            {isOwner && <span>You</span>}
          </div>
        </div>
        <div style={{ textAlign: 'right' }}>
          <div style={{ fontSize: 24, fontWeight: 700 }}>{data.repositories.length}</div>
          <div style={{ color: 'var(--text-muted)', fontSize: 12 }}>
            {data.repositories.length === 1 ? 'repository' : 'repositories'} visible
          </div>
        </div>
      </div>

      {data.repositories.length === 0 ? (
        <div className="empty-state">
          <p>{isOwner ? 'You do not have any visible repositories yet.' : 'No public repositories yet.'}</p>
          {isOwner && <Link to="/new" className="btn btn-primary">Create repository</Link>}
        </div>
      ) : (
        <div className="card">
          <ul className="repo-list">
            {data.repositories.map((repo) => (
              <li key={repo.id} className="repo-item">
                <div>
                  <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                    <Link to={`/${repo.owner_name}/${repo.name}`} className="repo-name">
                      {repo.owner_name}/{repo.name}
                    </Link>
                    {repo.is_private && <span className="badge badge-private">Private</span>}
                  </div>
                  {repo.description && <div className="repo-desc">{repo.description}</div>}
                  <div className="repo-meta">
                    <span>Updated {formatDate(repo.updated_at)}</span>
                    <span>Created {formatDate(repo.created_at)}</span>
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
