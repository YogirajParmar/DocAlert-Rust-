import './App.css';
import { Login } from './components/Login';
import { SignUp } from './components/SignUp';
import { HomePage } from './components/home/home';
import { Routes, Route, Navigate } from 'react-router-dom';
import { useEffect, useState } from 'react';
import { Toaster } from 'react-hot-toast';
import { tauriInvoke } from './lib/tauri';
import type { CurrentUser } from './lib/current-user';

function App() {
  const [user, setUser] = useState<CurrentUser | null>(null);
  const [checkingSession, setCheckingSession] = useState(true);

  useEffect(() => {
    tauriInvoke<CurrentUser | null>('get_current_user')
      .then(setUser)
      .catch(() => setUser(null))
      .finally(() => setCheckingSession(false));
  }, []);

  const logout = async () => {
    await tauriInvoke('logout');
    setUser(null);
  };

  if (checkingSession) {
    return <div className='min-h-screen grid place-items-center'>Opening DocAlert...</div>;
  }

  return (
    <>
      <Toaster position='top-right' />
      <Routes>
        <Route path='/' element={user ? <Navigate to='/home' replace /> : <Login onLogin={setUser} />} />
        <Route path='/signup' element={user ? <Navigate to='/home' replace /> : <SignUp />} />
        <Route path='/home' element={user ? <HomePage user={user} onUserUpdate={setUser} onLogout={logout} /> : <Navigate to='/' replace />} />
        <Route path='*' element={<Navigate to={user ? '/home' : '/'} replace />} />
      </Routes>
    </>
  );
}

export default App;
