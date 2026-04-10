import { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { api, User } from '../api/client';

interface Props {
  user: User;
}

export default function NewRepoPage({ user }: Props) {
  const navigate = useNavigate();
  const [name, setName] = useState('');
  const [description, setDescription] = useState('');
  const [isPrivate, setIsPrivate] = useState(false);
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoading(true);

    const res = await api.createRepo(name, description, isPrivate);
    if (res.success && res.data) {
      navigate(`/${user.username}/${res.data.name}`);
    } else {
      setError(res.message || 'Failed to create repository');
    }
    setLoading(false);
  };

  return (
    <div className="container">
      <div className="page-header">
        <h1>New Repository</h1>
      </div>
      <div className="card" style={{ maxWidth: 600 }}>
        <div style={{ padding: 24 }}>
          {error && <div className="error-msg">{error}</div>}
          <form onSubmit={handleSubmit}>
            <div className="form-group">
              <label>Owner</label>
              <input className="form-input" value={user.username} disabled />
            </div>
            <div className="form-group">
              <label>Repository name</label>
              <input
                className="form-input"
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="my-awesome-project"
                required
                autoFocus
                pattern="[a-zA-Z0-9._-]+"
                title="Only alphanumeric characters, hyphens, underscores, and dots"
              />
            </div>
            <div className="form-group">
              <label>Description <span style={{ color: 'var(--text-muted)', fontWeight: 400 }}>(optional)</span></label>
              <input
                className="form-input"
                value={description}
                onChange={(e) => setDescription(e.target.value)}
                placeholder="Short description of your repository"
              />
            </div>
            <div className="form-group">
              <label className="form-checkbox">
                <input type="checkbox" checked={isPrivate} onChange={(e) => setIsPrivate(e.target.checked)} />
                Private repository
              </label>
            </div>
            <button className="btn btn-primary" style={{ width: '100%' }} disabled={loading}>
              {loading ? 'Creating...' : 'Create Repository'}
            </button>
          </form>
        </div>
      </div>
    </div>
  );
}
