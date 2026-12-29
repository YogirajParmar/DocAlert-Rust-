import { useEffect, useId, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { tauriInvoke } from '../../lib/tauri';
import toast from 'react-hot-toast';

export type OptionKind = 'category' | 'location' | 'document_type';

type MenuPosition = { top: number; left: number; width: number; maxHeight: number };

export function CreatableDropdown({ kind, label, value, onChange, required = false }: {
  kind: OptionKind;
  label: string;
  value: string;
  onChange: (value: string) => void;
  required?: boolean;
}) {
  const id = useId();
  const triggerRef = useRef<HTMLButtonElement>(null);
  const menuRef = useRef<HTMLDivElement>(null);
  const searchRef = useRef<HTMLInputElement>(null);
  const [options, setOptions] = useState<string[]>([]);
  const [open, setOpen] = useState(false);
  const [search, setSearch] = useState('');
  const [adding, setAdding] = useState(false);
  const [newOption, setNewOption] = useState('');
  const [saving, setSaving] = useState(false);
  const [position, setPosition] = useState<MenuPosition>({ top: 0, left: 0, width: 0, maxHeight: 280 });

  useEffect(() => {
    tauriInvoke<string[]>('list_dropdown_options', { kind })
      .then(setOptions)
      .catch(() => toast.error(`Could not load ${label.toLowerCase()} options`));
  }, [kind, label]);

  useEffect(() => {
    if (!open) return;
    const updatePosition = () => {
      const rect = triggerRef.current?.getBoundingClientRect();
      if (!rect) return;
      const below = window.innerHeight - rect.bottom;
      const above = rect.top;
      const placeAbove = below < 250 && above > below;
      const available = Math.max(120, (placeAbove ? above : below) - 12);
      const maxHeight = Math.min(280, available);
      setPosition({
        top: placeAbove ? rect.top - maxHeight - 4 : rect.bottom + 4,
        left: rect.left,
        width: rect.width,
        maxHeight,
      });
    };
    const closeOnOutsideClick = (event: MouseEvent) => {
      const target = event.target as Node;
      if (!triggerRef.current?.contains(target) && !menuRef.current?.contains(target)) setOpen(false);
    };
    updatePosition();
    window.addEventListener('resize', updatePosition);
    window.addEventListener('scroll', updatePosition, true);
    document.addEventListener('mousedown', closeOnOutsideClick);
    searchRef.current?.focus();
    return () => {
      window.removeEventListener('resize', updatePosition);
      window.removeEventListener('scroll', updatePosition, true);
      document.removeEventListener('mousedown', closeOnOutsideClick);
    };
  }, [open]);

  const filtered = options.filter(option => option.toLowerCase().includes(search.trim().toLowerCase()));
  const select = (option: string) => {
    onChange(option);
    setSearch('');
    setAdding(false);
    setOpen(false);
    triggerRef.current?.focus();
  };
  const create = async () => {
    const trimmed = newOption.trim();
    if (!trimmed || saving) return;
    setSaving(true);
    try {
      const saved = await tauriInvoke<string>('create_dropdown_option', { kind, label: trimmed });
      setOptions(current => current.some(option => option.toLowerCase() === saved.toLowerCase()) ? current : [...current, saved].sort((a, b) => a.localeCompare(b)));
      setNewOption('');
      select(saved);
    } catch (error) {
      toast.error(String(error));
    } finally {
      setSaving(false);
    }
  };

  return <div className='mb-5'>
    <label id={`${id}-label`} className='mb-2 block text-sm font-medium text-gray-900'>{label}{required && <span className='text-red-600'> *</span>}</label>
    <button ref={triggerRef} type='button' aria-labelledby={`${id}-label`} aria-haspopup='listbox' aria-expanded={open}
      onClick={() => { setOpen(current => !current); setAdding(false); setSearch(''); }}
      className='flex w-full items-center justify-between rounded-lg border border-gray-300 bg-gray-50 p-2.5 text-left text-sm text-gray-900 focus:border-blue-500 focus:outline-none focus:ring-2 focus:ring-blue-500'>
      <span className={value ? '' : 'text-gray-500'}>{value || `Select ${label.toLowerCase()}`}</span>
      <svg className='ml-2 h-4 w-4 shrink-0 text-gray-500' fill='none' stroke='currentColor' viewBox='0 0 24 24' aria-hidden='true'><path strokeLinecap='round' strokeLinejoin='round' strokeWidth={2} d='m6 9 6 6 6-6' /></svg>
    </button>
    {open && createPortal(<div ref={menuRef} className='fixed z-[100] overflow-y-auto rounded-lg border border-gray-200 bg-white p-2 shadow-xl' style={position}
      onKeyDown={event => { if (event.key === 'Escape') { setOpen(false); triggerRef.current?.focus(); } }}>
      {!adding ? <>
        <input ref={searchRef} type='search' aria-label={`Search ${label.toLowerCase()}`} placeholder={`Search ${label.toLowerCase()}`}
          value={search} onChange={event => setSearch(event.target.value)} className='mb-2 w-full rounded-md border border-gray-300 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500' />
        <div role='listbox' aria-labelledby={`${id}-label`}>
          {filtered.map(option => <button role='option' aria-selected={option === value} type='button' key={option}
            onClick={() => select(option)} className='block w-full rounded-md px-3 py-2 text-left text-sm text-gray-800 hover:bg-blue-50'>{option}</button>)}
          {!filtered.length && <p className='px-3 py-2 text-sm text-gray-500'>No options found</p>}
        </div>
        <button type='button' className='mt-1 w-full border-t border-gray-200 px-3 py-2 text-left text-sm font-medium text-blue-700 hover:bg-blue-50'
          onClick={() => { setNewOption(search); setAdding(true); }}>+ Add new {label.toLowerCase()}</button>
      </> : <div>
        <label className='mb-2 block text-sm font-medium text-gray-900' htmlFor={`${id}-new`}>New {label.toLowerCase()}</label>
        <input id={`${id}-new`} autoFocus maxLength={100} value={newOption} onChange={event => setNewOption(event.target.value)}
          onKeyDown={event => { if (event.key === 'Enter') { event.preventDefault(); void create(); } }}
          className='w-full rounded-md border border-gray-300 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500' />
        <div className='mt-2 flex gap-2'>
          <button type='button' disabled={!newOption.trim() || saving} onClick={create} className='rounded-md bg-blue-600 px-3 py-1.5 text-sm text-white disabled:opacity-50'>{saving ? 'Adding...' : 'Add option'}</button>
          <button type='button' onClick={() => setAdding(false)} className='rounded-md border border-gray-300 px-3 py-1.5 text-sm'>Back</button>
        </div>
      </div>}
    </div>, document.body)}
  </div>;
}
