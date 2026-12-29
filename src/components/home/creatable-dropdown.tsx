import { useEffect, useId, useState } from 'react';
import { tauriInvoke } from '../../lib/tauri';
import toast from 'react-hot-toast';

export type OptionKind = 'category' | 'location' | 'document_type';

export function CreatableDropdown({ kind, label, value, onChange, required = false }: {
  kind: OptionKind; label: string; value: string; onChange: (value: string) => void; required?: boolean;
}) {
  const id = useId();
  const [options, setOptions] = useState<string[]>([]);
  const [query, setQuery] = useState('');
  const [open, setOpen] = useState(false);
  useEffect(() => {
    tauriInvoke<string[]>('list_dropdown_options', { kind }).then(setOptions).catch(() => toast.error(`Could not load ${label.toLowerCase()} options`));
  }, [kind, label]);
  const matching = options.filter(option => option.toLowerCase().includes(query.toLowerCase()));
  const existing = options.find(option => option.toLowerCase() === query.trim().toLowerCase());
  const create = async () => {
    try {
      const saved = await tauriInvoke<string>('create_dropdown_option', { kind, label: query.trim() });
      setOptions(current => current.some(option => option.toLowerCase() === saved.toLowerCase()) ? current : [...current, saved]);
      onChange(saved);
      setQuery('');
      setOpen(false);
    } catch (error) { toast.error(String(error)); }
  };
  return <div className='mb-5 relative'>
    <label htmlFor={id} className='block mb-2 text-sm font-medium text-gray-900'>{label}</label>
    <input id={id} className='w-full rounded-lg border border-gray-300 bg-gray-50 p-2.5 text-sm' value={open ? query : value}
      placeholder={`Search or add ${label.toLowerCase()}`} required={required && !value}
      onFocus={() => { setQuery(''); setOpen(true); }}
      onChange={event => { setQuery(event.target.value); setOpen(true); }}
      onBlur={() => window.setTimeout(() => setOpen(false), 150)} />
    {open && <div className='absolute z-50 mt-1 max-h-44 w-full overflow-y-auto rounded-lg border bg-white shadow-lg'>
      {matching.map(option => <button type='button' key={option} className='block w-full p-2 text-left text-sm hover:bg-gray-100' onMouseDown={event => event.preventDefault()} onClick={() => { onChange(option); setOpen(false); }}>{option}</button>)}
      {query.trim() && !existing && <button type='button' className='block w-full p-2 text-left text-sm font-medium text-blue-700 hover:bg-gray-100' onMouseDown={event => event.preventDefault()} onClick={create}>Create “{query.trim()}”</button>}
    </div>}
  </div>;
}
