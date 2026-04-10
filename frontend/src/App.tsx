import { Routes, Route, Navigate } from 'react-router-dom';
import { useAuth } from './hooks/useAuth';
import Header from './components/Header';
import LoginPage from './pages/LoginPage';
import DashboardPage from './pages/DashboardPage';
import RepoPage from './pages/RepoPage';
import AdminPage from './pages/AdminPage';
import NewRepoPage from './pages/NewRepoPage';
import UserPage from './pages/UserPage';

function App() {
  const auth = useAuth();

  if (auth.loading) {
    return <div className="spinner">Loading...</div>;
  }

  return (
    <>
      <Header user={auth.user} onLogout={auth.logout} />
      <Routes>
        <Route path="/login" element={
          auth.user ? <Navigate to="/" /> : <LoginPage onLogin={auth.login} onRegister={auth.register} />
        } />
        <Route path="/" element={
          auth.user ? <DashboardPage user={auth.user} /> : <Navigate to="/login" />
        } />
        <Route path="/new" element={
          auth.user ? <NewRepoPage user={auth.user} /> : <Navigate to="/login" />
        } />
        <Route path="/admin" element={
          auth.user?.is_admin ? <AdminPage /> : <Navigate to="/" />
        } />
        <Route path="/:owner" element={<UserPage currentUser={auth.user} />} />
        <Route path="/:owner/:name/*" element={<RepoPage user={auth.user} />} />
      </Routes>
    </>
  );
}

export default App;
