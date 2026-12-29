import { useEffect, useState } from 'react';
import { getVersion } from '@tauri-apps/api/app';
import { invoke } from '@tauri-apps/api/core';
import { tauriInvoke } from '../../lib/tauri';

type AvailableUpdate = { version: string; notes?: string | null };

export function UpdateControl() {
  const [version, setVersion] = useState('');
  const [available, setAvailable] = useState<AvailableUpdate | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  useEffect(() => {
    getVersion().then(setVersion).catch(() => {});
    if (!import.meta.env.DEV) {
      invoke<AvailableUpdate | null>('check_for_update').then(setAvailable).catch(() => {});
    }
  }, []);

  async function check() {
    setBusy(true);
    setError('');
    try {
      setAvailable(await tauriInvoke<AvailableUpdate | null>('check_for_update'));
    } catch (cause) {
      setError(typeof cause === 'string' ? cause : 'Could not check for updates');
    } finally {
      setBusy(false);
    }
  }

  async function install() {
    if (!available) return;
    setBusy(true);
    setError('');
    try {
      await tauriInvoke('install_update', { expectedVersion: available.version });
    } catch (cause) {
      setError(typeof cause === 'string' ? cause : 'Could not install update');
      setBusy(false);
    }
  }

  return (
    <div className='mx-auto mt-4 flex w-full max-w-7xl flex-wrap items-center gap-3 px-1 py-2 text-sm text-gray-600'>
      <span>DocAlert {version ? `v${version}` : ''}</span>
      <button type='button' onClick={check} disabled={busy} className='underline disabled:opacity-50'>
        {busy ? 'Working...' : 'Check for updates'}
      </button>
      {available && (
        <div className='flex items-center gap-2'>
          <span>Version {available.version} is available.</span>
          <button type='button' onClick={install} disabled={busy} className='rounded bg-black px-3 py-1 text-white disabled:opacity-50'>
            Download and install
          </button>
        </div>
      )}
      {error && <p role='alert' className='w-full text-red-700'>{error}</p>}
    </div>
  );
}
