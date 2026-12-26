import { useState, type FormEvent } from 'react';
import { tauriInvoke } from '../../lib/tauri';
import toast from 'react-hot-toast';

export function ChangePasswordModal({ onClose }: { onClose: () => void }) {
  const [currentPassword, setCurrentPassword] = useState('');
  const [newPassword, setNewPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  async function submit(event: FormEvent) {
    event.preventDefault();
    if (newPassword !== confirmPassword) {
      setError('New passwords do not match');
      return;
    }
    setBusy(true);
    setError('');
    try {
      await tauriInvoke('change_password', { currentPassword, newPassword });
      toast.success('Password changed');
      onClose();
    } catch (cause) {
      setError(typeof cause === 'string' ? cause : 'Unable to change password');
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className='fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4'>
      <form onSubmit={submit} role='dialog' aria-modal='true' aria-label='Change password'
        className='w-full max-w-md space-y-4 rounded-xl bg-white p-6 shadow-xl'>
        <div className='flex items-center justify-between'>
          <h2 className='text-xl font-semibold'>Change password</h2>
          <button type='button' onClick={onClose} aria-label='Close' className='p-1'>✕</button>
        </div>
        {([
          ['Current password', currentPassword, setCurrentPassword],
          ['New password', newPassword, setNewPassword],
          ['Confirm new password', confirmPassword, setConfirmPassword],
        ] as const).map(([label, value, setValue]) => (
          <label key={label} className='block text-sm font-medium'>
            {label}
            <input type='password' autoComplete={label === 'Current password' ? 'current-password' : 'new-password'}
              value={value} onChange={(event) => setValue(event.target.value)} required
              minLength={label === 'Current password' ? undefined : 8}
              className='mt-1 w-full rounded-lg border border-gray-300 p-2' />
          </label>
        ))}
        {error && <p role='alert' className='text-sm text-red-700'>{error}</p>}
        <button type='submit' disabled={busy} className='rounded-lg bg-black px-4 py-2 text-white disabled:opacity-50'>
          {busy ? 'Saving...' : 'Save password'}
        </button>
      </form>
    </div>
  );
}
