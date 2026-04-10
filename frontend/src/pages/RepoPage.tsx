import { useState, useEffect } from 'react';
import { useParams, Link, useNavigate, useLocation } from 'react-router-dom';
import { api, Repository, CommitInfo, TreeEntry, FileContent, BranchInfo, User } from '../api/client';

interface Props {
  user: User | null;
}

type Tab = 'code' | 'commits';

export default function RepoPage({ user }: Props) {
  const { owner, name, '*': wildcard } = useParams();
  const navigate = useNavigate();
  const location = useLocation();

  const [repo, setRepo] = useState<Repository | null>(null);
  const [tab, setTab] = useState<Tab>('code');
  const [branches, setBranches] = useState<BranchInfo[]>([]);
  const [currentBranch, setCurrentBranch] = useState('main');
  const [tree, setTree] = useState<TreeEntry[]>([]);
  const [commits, setCommits] = useState<CommitInfo[]>([]);
  const [fileContent, setFileContent] = useState<FileContent | null>(null);
  const [currentPath, setCurrentPath] = useState('');
  const [viewingFile, setViewingFile] = useState(false);
  const [loading, setLoading] = useState(true);
  const [commitPage, setCommitPage] = useState(1);
  const [error, setError] = useState('');

  useEffect(() => {
    if (!owner || !name) return;

    // Parse path from wildcard
    const path = wildcard || '';
    const isCommits = path === 'commits' || path.startsWith('commits');

    if (isCommits) {
      setTab('commits');
    } else {
      setTab('code');
      setCurrentPath(path.replace(/^tree\//, ''));
    }

    Promise.all([
      api.getRepo(owner, name),
      api.listBranches(owner, name),
    ]).then(([repoRes, branchRes]) => {
      if (repoRes.success && repoRes.data) setRepo(repoRes.data);
      else setError('Repository not found');
      if (branchRes.success && branchRes.data) {
        setBranches(branchRes.data);
        const head = branchRes.data.find(b => b.is_head);
        if (head) setCurrentBranch(head.name);
      }
      setLoading(false);
    });
  }, [owner, name]);

  useEffect(() => {
    if (!owner || !name || !repo) return;
    if (tab === 'code') {
      loadTree(currentPath);
    } else {
      loadCommits();
    }
  }, [tab, currentBranch, repo]);

  const loadTree = async (path: string) => {
    if (!owner || !name) return;
    setViewingFile(false);
    setFileContent(null);
    const res = await api.listTree(owner, name, path || undefined, currentBranch);
    if (res.success && res.data) {
      setTree(res.data);
    }
    setCurrentPath(path);
  };

  const loadFile = async (path: string) => {
    if (!owner || !name) return;
    const res = await api.getBlob(owner, name, path, currentBranch);
    if (res.success && res.data) {
      setFileContent(res.data);
      setViewingFile(true);
      setCurrentPath(path);
    }
  };

  const loadCommits = async (page = 1) => {
    if (!owner || !name) return;
    const res = await api.listCommits(owner, name, currentBranch, page);
    if (res.success && res.data) {
      setCommits(res.data);
      setCommitPage(page);
    }
  };

  const handleTreeClick = (entry: TreeEntry) => {
    const newPath = currentPath ? `${currentPath}/${entry.name}` : entry.name;
    if (entry.entry_type === 'tree') {
      loadTree(newPath);
    } else {
      loadFile(newPath);
    }
  };

  const handleDelete = async () => {
    if (!owner || !name) return;
    if (!confirm(`Delete repository ${owner}/${name}? This cannot be undone.`)) return;
    const res = await api.deleteRepo(owner, name);
    if (res.success) navigate('/');
  };

  const formatSize = (bytes: number | null) => {
    if (bytes === null) return '';
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  };

  const formatDate = (d: string) => {
    const date = new Date(d.includes('Z') ? d : d + 'Z');
    return date.toLocaleDateString('ko-KR', {
      year: 'numeric', month: 'short', day: 'numeric',
      hour: '2-digit', minute: '2-digit'
    });
  };

  if (loading) return <div className="spinner">Loading...</div>;
  if (error) return <div className="container"><div className="error-msg" style={{ marginTop: 24 }}>{error}</div></div>;
  if (!repo) return null;

  const pathParts = currentPath ? currentPath.split('/') : [];
  const isOwner = user?.id === repo.owner_id || user?.is_admin;

  return (
    <div className="container" style={{ paddingTop: 24 }}>
      {/* Repo header */}
      <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: 16 }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
          <h1 style={{ fontSize: 20, fontWeight: 400 }}>
            <Link to={`/${repo.owner_name}`} style={{ color: 'var(--accent)' }}>{repo.owner_name}</Link>
            <span style={{ color: 'var(--text-muted)', margin: '0 4px' }}>/</span>
            <Link to={`/${repo.owner_name}/${repo.name}`} style={{ color: 'var(--accent)', fontWeight: 700 }}>{repo.name}</Link>
          </h1>
          {repo.is_private && <span className="badge badge-private">Private</span>}
        </div>
        {isOwner && (
          <button className="btn btn-danger btn-sm" onClick={handleDelete}>Delete</button>
        )}
      </div>
      {repo.description && <p style={{ color: 'var(--text-secondary)', fontSize: 14, marginBottom: 16 }}>{repo.description}</p>}

      {/* Tabs */}
      <div className="tabs">
        <button className={`tab ${tab === 'code' ? 'active' : ''}`} onClick={() => { setTab('code'); loadTree(''); }}>
          Code
        </button>
        <button className={`tab ${tab === 'commits' ? 'active' : ''}`} onClick={() => { setTab('commits'); loadCommits(); }}>
          Commits
        </button>
      </div>

      {/* Branch selector */}
      <div style={{ display: 'flex', alignItems: 'center', gap: 12, marginBottom: 16 }}>
        <select
          value={currentBranch}
          onChange={(e) => {
            setCurrentBranch(e.target.value);
            setCurrentPath('');
          }}
          style={{
            background: 'var(--bg-tertiary)',
            border: '1px solid var(--border)',
            color: 'var(--text-primary)',
            padding: '5px 12px',
            borderRadius: 'var(--radius)',
            fontSize: 14,
          }}
        >
          {branches.map((b) => (
            <option key={b.name} value={b.name}>{b.name}</option>
          ))}
        </select>
      </div>

      {tab === 'code' && !viewingFile && (
        <>
          {/* Breadcrumb */}
          {currentPath && (
            <div className="breadcrumb">
              <a href="#" onClick={(e) => { e.preventDefault(); loadTree(''); }}>{repo.name}</a>
              {pathParts.map((part, i) => (
                <span key={i}>
                  <span className="sep">/</span>
                  {i === pathParts.length - 1 ? (
                    <span>{part}</span>
                  ) : (
                    <a href="#" onClick={(e) => {
                      e.preventDefault();
                      loadTree(pathParts.slice(0, i + 1).join('/'));
                    }}>{part}</a>
                  )}
                </span>
              ))}
            </div>
          )}

          {/* File tree */}
          <div className="card">
            <ul className="tree-list">
              {currentPath && (
                <li className="tree-item" style={{ cursor: 'pointer' }} onClick={() => {
                  const parent = pathParts.slice(0, -1).join('/');
                  loadTree(parent);
                }}>
                  <span className="tree-icon">📁</span>
                  <span className="tree-name">..</span>
                </li>
              )}
              {tree.map((entry) => (
                <li key={entry.id} className="tree-item" style={{ cursor: 'pointer' }} onClick={() => handleTreeClick(entry)}>
                  <span className="tree-icon">{entry.entry_type === 'tree' ? '📁' : '📄'}</span>
                  <span className="tree-name">
                    <a href="#" onClick={(e) => e.preventDefault()}>{entry.name}</a>
                  </span>
                  <span className="tree-size">{formatSize(entry.size)}</span>
                </li>
              ))}
            </ul>
          </div>
        </>
      )}

      {tab === 'code' && viewingFile && fileContent && (
        <>
          {/* Breadcrumb */}
          <div className="breadcrumb">
            <a href="#" onClick={(e) => { e.preventDefault(); loadTree(''); }}>{repo.name}</a>
            {pathParts.map((part, i) => (
              <span key={i}>
                <span className="sep">/</span>
                {i === pathParts.length - 1 ? (
                  <span style={{ fontWeight: 600 }}>{part}</span>
                ) : (
                  <a href="#" onClick={(e) => {
                    e.preventDefault();
                    loadTree(pathParts.slice(0, i + 1).join('/'));
                  }}>{part}</a>
                )}
              </span>
            ))}
          </div>

          <div className="card">
            <div className="card-header">
              <span style={{ fontSize: 14 }}>{fileContent.name} · {formatSize(fileContent.size)}</span>
              <button className="btn btn-sm" onClick={() => loadTree(pathParts.slice(0, -1).join('/'))}>
                Back
              </button>
            </div>
            <div className="code-viewer">
              <pre>{fileContent.content}</pre>
            </div>
          </div>
        </>
      )}

      {tab === 'commits' && (
        <div className="card">
          {commits.length === 0 ? (
            <div className="empty-state"><p>No commits yet</p></div>
          ) : (
            <>
              <ul className="commit-list">
                {commits.map((commit) => (
                  <li key={commit.id} className="commit-item">
                    <div style={{ flex: 1, minWidth: 0 }}>
                      <div className="commit-message">{commit.message}</div>
                      <div className="commit-meta">
                        {commit.author_name} · {formatDate(commit.date)}
                      </div>
                    </div>
                    <span className="commit-sha">{commit.short_id}</span>
                  </li>
                ))}
              </ul>
              <div style={{ padding: 12, display: 'flex', justifyContent: 'center', gap: 8 }}>
                {commitPage > 1 && (
                  <button className="btn btn-sm" onClick={() => loadCommits(commitPage - 1)}>Previous</button>
                )}
                {commits.length >= 20 && (
                  <button className="btn btn-sm" onClick={() => loadCommits(commitPage + 1)}>Next</button>
                )}
              </div>
            </>
          )}
        </div>
      )}
    </div>
  );
}
