import { useState, type FormEvent } from 'react';
import toast from 'react-hot-toast';
import { tauriInvoke } from '../../lib/tauri';
import { CreatableDropdown } from './creatable-dropdown';
import type { Asset } from './types';

export function AssetForm({ asset, onSaved, onCancel }: { asset?: Asset; onSaved: (asset: Asset) => void; onCancel: () => void }) {
  const [vehicleNumber, setVehicleNumber] = useState(asset?.vehicleNumber ?? '');
  const [category, setCategory] = useState(asset?.category ?? '');
  const [purchaseDate, setPurchaseDate] = useState(asset?.purchaseDate ?? '');
  const [location, setLocation] = useState(asset?.location ?? '');
  const [ageOverride, setAgeOverride] = useState<number | null>(asset?.ageOverride ?? null);
  const [manual, setManual] = useState(asset?.ageOverride !== null && asset?.ageOverride !== undefined);
  const [busy, setBusy] = useState(false);
  const today = new Date();
  const currentMonthDay = `${String(today.getMonth() + 1).padStart(2, '0')}-${String(today.getDate()).padStart(2, '0')}`;
  const computedAge = purchaseDate ? Math.max(0, today.getFullYear() - Number(purchaseDate.slice(0, 4)) - (currentMonthDay < purchaseDate.slice(5) ? 1 : 0)) : null;
  const save = async (event: FormEvent) => {
    event.preventDefault();
    if (busy) return;
    setBusy(true);
    try {
      const saved = await tauriInvoke<Asset>(asset ? 'update_asset' : 'create_asset', {
        ...(asset ? { id: asset.id } : {}), payload: { vehicleNumber, category, purchaseDate: purchaseDate || null, ageOverride: manual ? ageOverride : null, location },
      });
      onSaved(saved);
    } catch (error) { toast.error(String(error)); }
    finally { setBusy(false); }
  };
  return <form onSubmit={save} className='space-y-4'>
    <CreatableDropdown kind='category' label='Category' value={category} onChange={setCategory} required />
    <label className='block text-sm font-medium'>Vehicle number<input className='mt-2 w-full rounded-lg border border-gray-300 p-2.5' required maxLength={40} value={vehicleNumber} onChange={event => setVehicleNumber(event.target.value)} /></label>
    <label className='block text-sm font-medium'>Purchase date<input className='mt-2 w-full rounded-lg border border-gray-300 p-2.5' type='date' max={new Date().toISOString().slice(0, 10)} value={purchaseDate} onChange={event => setPurchaseDate(event.target.value)} /></label>
    <div><label className='block text-sm font-medium'>Age (years)<input className='mt-2 w-full rounded-lg border border-gray-300 p-2.5 disabled:bg-gray-100' type='number' min={0} max={200} disabled={!manual} value={manual ? ageOverride ?? '' : computedAge ?? ''} onChange={event => setAgeOverride(event.target.value === '' ? null : Number(event.target.value))} /></label>
      <label className='mt-2 flex gap-2 text-sm'><input type='checkbox' checked={manual} onChange={event => setManual(event.target.checked)} /> Adjust manually</label>
      <p className='mt-1 text-xs text-gray-500'>Age is automatically calculated from the purchase date. You can adjust it manually if required.</p></div>
    <CreatableDropdown kind='location' label='Plant / Location' value={location} onChange={setLocation} required />
    <div className='flex gap-2'><button disabled={busy || !category || !location || !vehicleNumber.trim() || (manual && ageOverride === null)} className='rounded-lg bg-black px-4 py-2 text-white disabled:opacity-50'>{busy ? 'Saving...' : 'Save vehicle'}</button><button type='button' className='rounded-lg border px-4 py-2' onClick={onCancel}>Cancel</button></div>
  </form>;
}
