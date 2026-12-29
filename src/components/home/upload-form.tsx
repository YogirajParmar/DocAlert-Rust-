import { useEffect, useState, type FormEvent } from 'react';
import toast from 'react-hot-toast';
import { tauriInvoke } from '../../lib/tauri';
import { AssetForm } from './asset-form';
import { CreatableDropdown } from './creatable-dropdown';
import type { Asset, DocumentFormData } from './types';

const empty: DocumentFormData = { assetId: null, documentType: '', vehicleNumber: '', vehicleType: '', issueDate: '', expirationDate: '' };

export function UploadForm({ handleFormSubmit, isSubmitting, initialData }: {
  handleFormSubmit: (data: DocumentFormData, resetForm: () => void) => Promise<void>;
  isSubmitting: boolean;
  initialData?: DocumentFormData;
}) {
  const [form, setForm] = useState<DocumentFormData>(initialData ?? empty);
  const [assets, setAssets] = useState<Asset[]>([]);
  const [query, setQuery] = useState('');
  const [creating, setCreating] = useState(false);
  useEffect(() => { tauriInvoke<Asset[]>('list_assets').then(setAssets).catch(error => toast.error(String(error))); }, []);
  const selected = assets.find(asset => asset.id === form.assetId);
  const submit = (event: FormEvent) => { event.preventDefault(); handleFormSubmit(form, () => setForm(empty)); };
  return <form onSubmit={submit} className='w-full space-y-4 px-4'>
    <CreatableDropdown kind='document_type' label='Document type' value={form.documentType} onChange={documentType => setForm(current => ({ ...current, documentType }))} required />
    <div><label className='block mb-2 text-sm font-medium'>Vehicle</label>
      <input aria-label='Search vehicles' className='mb-2 w-full rounded-lg border p-2.5 text-sm' placeholder='Search vehicles' value={query} onChange={event => setQuery(event.target.value)} />
      <select aria-label='Select vehicle' className='w-full rounded-lg border p-2.5 text-sm' value={form.assetId ?? ''} onChange={event => {
        const asset = assets.find(item => item.id === Number(event.target.value));
        setForm(current => ({ ...current, assetId: asset?.id ?? null, vehicleNumber: asset?.vehicleNumber ?? current.vehicleNumber, vehicleType: asset?.category ?? current.vehicleType }));
      }}><option value=''>Select a vehicle</option>{assets.filter(asset => asset.category && (asset.id === form.assetId || asset.vehicleNumber.toLowerCase().includes(query.toLowerCase()))).map(asset => <option key={asset.id} value={asset.id}>{asset.vehicleNumber} — {asset.category}</option>)}</select>
      <button type='button' className='mt-2 text-sm text-blue-700 underline' onClick={() => setCreating(true)}>Create new vehicle</button>
    </div>
    {creating && <div className='fixed inset-0 z-50 flex justify-end bg-black/30' onClick={() => setCreating(false)}><div className='h-full w-full max-w-md overflow-y-auto bg-white p-6 shadow-xl' onClick={event => event.stopPropagation()}><h3 className='mb-5 text-lg font-semibold'>New vehicle</h3><AssetForm onCancel={() => setCreating(false)} onSaved={asset => { setAssets(current => [...current, asset]); setForm(current => ({ ...current, assetId: asset.id, vehicleNumber: asset.vehicleNumber, vehicleType: asset.category ?? '' })); setCreating(false); }} /></div></div>}
    {!initialData?.assetId && initialData && <p className='text-xs text-amber-700'>Legacy document: select a vehicle to link it.</p>}
    <label className='block text-sm font-medium'>Vehicle type<input readOnly={!!form.assetId || !initialData} className='mt-2 w-full rounded-lg border bg-gray-50 p-2.5 text-sm' required value={selected?.category ?? form.vehicleType} onChange={event => setForm(current => ({ ...current, vehicleType: event.target.value }))} /></label>
    <label className='block text-sm font-medium'>Vehicle number<input readOnly={!!form.assetId || !initialData} className='mt-2 w-full rounded-lg border bg-gray-50 p-2.5 text-sm' required value={selected?.vehicleNumber ?? form.vehicleNumber} onChange={event => setForm(current => ({ ...current, vehicleNumber: event.target.value }))} /></label>
    <label className='block text-sm font-medium'>Issue date<input type='date' required className='mt-2 w-full rounded-lg border bg-gray-50 p-2.5 text-sm' value={form.issueDate} onChange={event => setForm(current => ({ ...current, issueDate: event.target.value }))} /></label>
    <label className='block text-sm font-medium'>Expiration date<input type='date' required min={form.issueDate} className='mt-2 w-full rounded-lg border bg-gray-50 p-2.5 text-sm' value={form.expirationDate} onChange={event => setForm(current => ({ ...current, expirationDate: event.target.value }))} /></label>
    <button type='submit' disabled={isSubmitting || (!initialData && !form.assetId) || !form.documentType || !form.vehicleNumber || !form.vehicleType || !form.issueDate || !form.expirationDate} className='rounded-lg bg-black px-4 py-2 text-white disabled:opacity-50'>{isSubmitting ? 'Saving...' : initialData ? 'Save changes' : 'Submit'}</button>
  </form>;
}
