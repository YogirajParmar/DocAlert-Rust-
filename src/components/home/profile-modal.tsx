import { useState, type FormEvent } from 'react';
import toast from 'react-hot-toast';
import { tauriInvoke } from '../../lib/tauri';
import type { CurrentUser } from '../../lib/current-user';

export function ProfileModal({ user, onSaved, onClose }: {
  user: CurrentUser;
  onSaved: (user: CurrentUser) => void;
  onClose: () => void;
}) {
  const [firstName, setFirstName] = useState(user.firstName);
  const [lastName, setLastName] = useState(user.lastName);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (busy) return;
    setBusy(true);
    setError('');
    try {
      const updated = await tauriInvoke<CurrentUser>('update_profile', { firstName: firstName.trim(), lastName: lastName.trim() });
      onSaved(updated);
      toast.success('Profile updated');
      onClose();
    } catch (cause) {
      setError(typeof cause === 'string' ? cause : 'Unable to update profile');
    } finally {
      setBusy(false);
    }
  };
  return <div className='fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4'>
    <form role='dialog' aria-modal='true' aria-label='My profile' onSubmit={submit}
      className='w-full max-w-md space-y-4 rounded-xl bg-white p-6 shadow-xl'>
      <div className='flex items-center justify-between'>
        <h2 className='text-xl font-semibold'>My Profile</h2>
        <button type='button' aria-label='Close profile' onClick={onClose} className='p-1'>✕</button>
      </div>
      <label className='block text-sm font-medium'>First name
        <input autoFocus type='text' autoComplete='given-name' required maxLength={100} value={firstName} onChange={event => setFirstName(event.target.value)}
          className='mt-1 w-full rounded-lg border border-gray-300 p-2' />
      </label>
      <label className='block text-sm font-medium'>Last name
        <input type='text' autoComplete='family-name' required maxLength={100} value={lastName} onChange={event => setLastName(event.target.value)}
          className='mt-1 w-full rounded-lg border border-gray-300 p-2' />
      </label>
      <label className='block text-sm font-medium'>Email
        <input type='email' readOnly value={user.email} className='mt-1 w-full rounded-lg border border-gray-300 bg-gray-100 p-2 text-gray-600' />
      </label>
      {error && <p role='alert' className='text-sm text-red-700'>{error}</p>}
      <div className='flex gap-2'>
        <button type='submit' disabled={busy || !firstName.trim() || !lastName.trim()}
          className='rounded-lg bg-black px-4 py-2 text-white disabled:opacity-50'>{busy ? 'Saving...' : 'Save changes'}</button>
        <button type='button' onClick={onClose} className='rounded-lg border border-gray-300 px-4 py-2 text-gray-700'>Cancel</button>
      </div>
    </form>
  </div>;
}
