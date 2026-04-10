import { useEffect, useRef, useState } from 'react';
import { useParams, Link, useNavigate } from 'react-router-dom';
import { api, Repository, CommitInfo, TreeEntry, FileContent, BranchInfo, User, CommitDetail } from '../api/client';

interface Props {
  user: User | null;
}

type Tab = 'code' | 'commits';

export default function RepoPage({ user }: Props) {
  const { owner, name, '*': wildcard } = useParams();
  const navigate = useNavigate();
  const [repo, setRepo] = useState<Repository | null>(null);
  const [tab, setTab] = useState<Tab>('code');
  const [branches, setBranches] = useState<BranchInfo[]>([]);
  const [currentBranch, setCurrentBranch] = useState('main');
  const [tree, setTree] = useState<TreeEntry[]>([]);
  const [commits, setCommits] = useState<CommitInfo[]>([]);
  // Commit detail loading/state
  const [selectedCommitId, setSelectedCommitId] = useState<string | null>(null);
  const [commitDetail, setCommitDetail] = useState<CommitDetail | null>(null);
  const [detailLoading, setDetailLoading] = useState(false);
  const [detailError, setDetailError] = useState<string | null>(null);
  const [fileContent, setFileContent] = useState<FileContent | null>(null);
  const [currentPath, setCurrentPath] = useState('');
  const [viewingFile, setViewingFile] = useState(false);
  const [loading, setLoading] = useState(true);
  const [commitPage, setCommitPage] = useState(1);
  const [error, setError] = useState('');
  // Copy-to-clipboard state for the clone URL
  const [copied, setCopied] = useState(false);
  // Local inline error for copy failures
  const [copyError, setCopyError] = useState<string | null>(null);
  const detailRequestIdRef = useRef(0);

  // Derive clone URL based on current origin and route params
  const origin = typeof window !== 'undefined' ? window.location.origin : '';
  const cloneUrlHttps = repo ? `${origin}/${repo.owner_name}/${repo.name}.git` : '';

  // Copy helper
  const copyCloneUrl = async () => {
    const url = cloneUrlHttps;
    if (!url) return;
    try {
      if (navigator.clipboard && navigator.clipboard.writeText) {
        await navigator.clipboard.writeText(url);
        setCopyError(null);
      } else {
        const ta = document.createElement('textarea');
        ta.value = url;
        document.body.appendChild(ta);
        ta.select();
        document.execCommand('copy');
        document.body.removeChild(ta);
      }
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
      setCopyError(null);
    } catch (err) {
      // Show a lightweight inline error instead of filtering through global error state
      setCopyError('Failed to copy to clipboard');
      setTimeout(() => setCopyError(null), 2000);
    }
  };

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
      setSelectedCommitId(null);
      setCommitDetail(null);
      setDetailError(null);
      setDetailLoading(false);
      loadTree(currentPath);
    } else {
      setSelectedCommitId(null);
      setCommitDetail(null);
      setDetailError(null);
      setDetailLoading(false);
      loadCommits();
    }
  }, [tab, currentBranch, repo]);

  useEffect(() => {
    setSelectedCommitId(null);
    setCommitDetail(null);
    setDetailError(null);
    setDetailLoading(false);
  }, [owner, name]);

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
    setSelectedCommitId(null);
    setCommitDetail(null);
    setDetailError(null);
    setDetailLoading(false);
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

  const loadCommitDetails = async (oid: string) => {
    // Fetch detailed commit info from backend; this relies on new API contract
    const requestId = ++detailRequestIdRef.current;
    setDetailLoading(true);
    setDetailError(null);
    try {
      const res = await api.getCommitDetails(owner!, name!, oid);
      if (requestId !== detailRequestIdRef.current) return;
      if (res.success && res.data) {
        setCommitDetail(res.data);
      } else {
        setDetailError(res.message || 'No details available for this commit');
        setCommitDetail(null);
      }
    } catch (e) {
      if (requestId !== detailRequestIdRef.current) return;
      setDetailError('Failed to load commit details');
      setCommitDetail(null);
    } finally {
      if (requestId !== detailRequestIdRef.current) return;
      setDetailLoading(false);
    }
  };

  const onSelectCommit = (commit: CommitInfo) => {
    // Avoid reloading if same commit selected
    if (selectedCommitId === commit.id) return;
    setSelectedCommitId(commit.id);
    // Clear previous details and load new
    setCommitDetail(null);
    loadCommitDetails(commit.id);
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
        {/* Left: title + meta */}
        <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
            <h1 style={{ fontSize: 20, fontWeight: 400 }}>
              <Link to={`/${repo.owner_name}`} style={{ color: 'var(--accent)' }}>{repo.owner_name}</Link>
              <span style={{ color: 'var(--text-muted)', margin: '0 4px' }}>/</span>
              <Link to={`/${repo.owner_name}/${repo.name}`} style={{ color: 'var(--accent)', fontWeight: 700 }}>{repo.name}</Link>
            </h1>
            {repo.is_private && <span className="badge badge-private">Private</span>}
          </div>

          {/* Inline Clone URL - visible without scrolling */}
          {repo && (
            <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
              <span style={{ fontSize: 12, color: 'var(--text-muted)' }}>Clone URL</span>
              <input readOnly value={cloneUrlHttps} style={{ width: 420, maxWidth: '60vw', padding: '6px 10px', borderRadius: 'var(--radius)', border: '1px solid var(--border)', background: 'var(--bg-primary)', color: 'var(--text-primary)' }} />
              <button className="btn btn-sm" onClick={copyCloneUrl} title="Copy clone URL">{copied ? 'Copied' : 'Copy'}</button>
              {copyError && <span style={{ color: 'var(--red)', fontSize: 12, marginLeft: 6 }}>{copyError}</span>}
            </div>
          )}
          {repo.description && <p style={{ color: 'var(--text-secondary)', fontSize: 14, marginTop: 8 }}>{repo.description}</p>}
        </div>
        {isOwner && (
          <button className="btn btn-danger btn-sm" onClick={handleDelete}>Delete</button>
        )}
      </div>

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
        <>
        <div className="card">
          {commits.length === 0 ? (
            <div className="empty-state"><p>No commits yet</p></div>
          ) : (
            <>
              <ul className="commit-list">
                {commits.map((commit) => (
                  <li
                    key={commit.id}
                    className={`commit-item${selectedCommitId === commit.id ? ' selected' : ''}`}
                    onClick={() => onSelectCommit(commit)}
                    style={{ cursor: 'pointer', background: selectedCommitId === commit.id ? 'var(--bg-tertiary)' : undefined, borderRadius: 6 }}
                  >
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

      {/* Commit detail panel */}
      <div style={{ marginTop: 12 }}>
        {detailLoading && (
          <div className="card" style={{ padding: 12 }}>
            <span>Loading commit details...</span>
          </div>
        )}
        {commitDetail && !detailLoading && (
          <div className="card" style={{ padding: 12 }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'baseline', marginBottom: 8 }}>
              <div style={{ display: 'flex', flexDirection: 'column' }}>
                <strong>Commit {commitDetail.short_id}</strong>
                <span style={{ fontSize: 12, color: 'var(--text-muted)' }}>Modified by {commitDetail.committer_name} &lt;{commitDetail.committer_email}&gt; • {formatDate(commitDetail.date)}</span>
                {(commitDetail.author_name !== commitDetail.committer_name || commitDetail.author_email !== commitDetail.committer_email) && (
                  <span style={{ fontSize: 12, color: 'var(--text-muted)' }}>Author {commitDetail.author_name} &lt;{commitDetail.author_email}&gt;</span>
                )}
              </div>
            </div>
            <div style={{ marginBottom: 8 }}>{commitDetail.message}</div>
            <div style={{ fontWeight: 600, marginTop: 8, marginBottom: 6 }}>Changed files</div>
            <div>
              {commitDetail.changes && commitDetail.changes.length > 0 ? (
                commitDetail.changes.map((chg) => (
                  <div key={chg.path} style={{ marginBottom: 14 }}>
                    <div style={{ fontFamily: 'monospace', fontSize: 12, color: 'var(--text-muted)' }}>
                      {chg.status}  {chg.path}
                      {chg.previous_path && chg.previous_path !== chg.path && ` (from ${chg.previous_path})`}
                    </div>
                    {chg.is_binary ? (
                      <div style={{ fontSize: 12, color: 'var(--text-muted)', marginTop: 4 }}>Binary file (not displayed)</div>
                    ) : chg.content !== undefined || chg.previous_content !== undefined ? (
                      <div style={{ display: 'grid', gap: 8, marginTop: 6 }}>
                        {chg.previous_content !== undefined && (
                          <div>
                            <div style={{ fontSize: 12, color: 'var(--text-muted)', marginBottom: 4 }}>Before</div>
                            <pre style={{ background: 'var(--bg-secondary)', padding: '8px', borderRadius: 6, border: '1px solid var(--border)', overflowX: 'auto' }}><code>{chg.previous_content || ''}</code></pre>
                          </div>
                        )}
                        {chg.content !== undefined && (
                          <div>
                            <div style={{ fontSize: 12, color: 'var(--text-muted)', marginBottom: 4 }}>After</div>
                            <pre style={{ background: 'var(--bg-secondary)', padding: '8px', borderRadius: 6, border: '1px solid var(--border)', overflowX: 'auto' }}><code>{chg.content || ''}</code></pre>
                          </div>
                        )}
                      </div>
                    ) : (
                      <div style={{ fontSize: 12, color: 'var(--text-muted)', marginTop: 4 }}>No textual content available</div>
                    )}
                  </div>
                ))
              ) : (
                <div style={{ color: 'var(--text-muted)' }}>No changed files data available.</div>
              )}
            </div>
          </div>
        )}
        {detailError && !detailLoading && (
          <div className="card" style={{ padding: 12, color: 'var(--text-muted)' }}>{detailError}</div>
        )}
      </div>
      </>
      )}
    </div>
  );
}
