import { useEffect, useRef, useState } from 'react';
import type { CurrentUser } from '../../lib/current-user';

export function ProfileMenu({ user, onProfile, onPassword, onLogout }: {
  user: CurrentUser;
  onProfile: () => void;
  onPassword: () => void;
  onLogout: () => void;
}) {
  const [open, setOpen] = useState(false);
  const menuRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const outside = (event: MouseEvent) => {
      if (!menuRef.current?.contains(event.target as Node)) setOpen(false);
    };
    const escape = (event: KeyboardEvent) => {
      if (event.key === 'Escape') setOpen(false);
    };
    document.addEventListener('mousedown', outside);
    document.addEventListener('keydown', escape);
    return () => {
      document.removeEventListener('mousedown', outside);
      document.removeEventListener('keydown', escape);
    };
  }, [open]);
  const choose = (action: () => void) => {
    setOpen(false);
    action();
  };
  return <div ref={menuRef} className='relative'>
    <button type='button' aria-label='Profile menu' aria-haspopup='menu' aria-expanded={open}
      onClick={() => setOpen(value => !value)}
      className='flex items-center gap-2 rounded-lg px-2 py-1 text-white hover:bg-gray-800 focus:outline-none focus:ring-2 focus:ring-white'>
      <span className='flex h-9 w-9 items-center justify-center rounded-full bg-gray-100 text-sm font-semibold text-gray-700' aria-hidden='true'>
        {user.firstName.charAt(0).toUpperCase()}{user.lastName.charAt(0).toUpperCase()}
      </span>
      <span className='hidden text-sm font-medium sm:inline'>{user.firstName}</span>
      <svg className='h-4 w-4 text-gray-300' fill='none' stroke='currentColor' viewBox='0 0 24 24' aria-hidden='true'><path strokeLinecap='round' strokeLinejoin='round' strokeWidth={2} d='m6 9 6 6 6-6' /></svg>
    </button>
    {open && <div role='menu' aria-label='Profile options' className='absolute right-0 top-full z-50 mt-2 w-56 rounded-lg border border-gray-200 bg-white py-1 text-gray-900 shadow-xl'>
      <div className='border-b border-gray-100 px-4 py-2'>
        <p className='truncate text-sm font-medium'>{user.firstName} {user.lastName}</p>
        <p className='truncate text-xs text-gray-500'>{user.email}</p>
      </div>
      <button role='menuitem' type='button' className='block w-full px-4 py-2 text-left text-sm hover:bg-gray-100' onClick={() => choose(onProfile)}>My Profile</button>
      <button role='menuitem' type='button' className='block w-full px-4 py-2 text-left text-sm hover:bg-gray-100' onClick={() => choose(onPassword)}>Change Password</button>
      <div className='my-1 border-t border-gray-100' />
      <button role='menuitem' type='button' className='block w-full px-4 py-2 text-left text-sm text-red-700 hover:bg-gray-100' onClick={() => choose(onLogout)}>Sign Out</button>
    </div>}
  </div>;
}
