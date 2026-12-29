import { useCallback, useEffect, useState } from 'react';
import toast from 'react-hot-toast';
import { tauriInvoke } from '../../lib/tauri';
import { AssetForm } from './asset-form';
import type { Asset } from './types';

export function AssetPage() {
  const [assets, setAssets] = useState<Asset[]>([]);
  const [search, setSearch] = useState('');
  const [category, setCategory] = useState('');
  const [location, setLocation] = useState('');
  const [page, setPage] = useState(1);
  const [editing, setEditing] = useState<Asset | null>(null);
  const [formOpen, setFormOpen] = useState(false);
  const refresh = useCallback(() => { tauriInvoke<Asset[]>('list_assets').then(setAssets).catch(error => toast.error(String(error))); }, []);
  useEffect(refresh, [refresh]);
  const filtered = assets.filter(asset =>
    (!search || `${asset.vehicleNumber} ${asset.category ?? ''} ${asset.location ?? ''}`.toLowerCase().includes(search.toLowerCase())) &&
    (!category || asset.category === category) && (!location || asset.location === location));
  const count = Math.max(1, Math.ceil(filtered.length / 10));
  const remove = async (asset: Asset) => {
    if (!window.confirm(`Delete vehicle ${asset.vehicleNumber}?`)) return;
    try { await tauriInvoke('delete_asset', { id: asset.id }); toast.success('Vehicle deleted'); refresh(); }
    catch (error) { toast.error(String(error)); }
  };
  return <div className='mx-auto max-w-7xl rounded-xl bg-white p-6 shadow-lg'>
    <div className='mb-5 flex items-center justify-between'><h2 className='text-xl font-semibold'>Asset Management</h2><button className='rounded-lg bg-black px-4 py-2 text-white' onClick={() => { setEditing(null); setFormOpen(true); }}>Add vehicle</button></div>
    <div className='mb-5 flex flex-wrap gap-3'>
      <input aria-label='Search vehicles' placeholder='Search vehicles' className='rounded-lg border p-2' value={search} onChange={event => { setSearch(event.target.value); setPage(1); }} />
      <select aria-label='Filter category' className='rounded-lg border p-2' value={category} onChange={event => { setCategory(event.target.value); setPage(1); }}><option value=''>All categories</option>{[...new Set(assets.map(asset => asset.category).filter((value): value is string => !!value))].map(value => <option key={value}>{value}</option>)}</select>
      <select aria-label='Filter plant' className='rounded-lg border p-2' value={location} onChange={event => { setLocation(event.target.value); setPage(1); }}><option value=''>All plants</option>{[...new Set(assets.map(asset => asset.location).filter((value): value is string => !!value))].map(value => <option key={value}>{value}</option>)}</select>
    </div>
    <div className='overflow-x-auto'><table className='w-full text-left text-sm'><thead className='bg-blue-50'><tr>{['Vehicle number', 'Category', 'Purchase date', 'Age', 'Current plant/location', 'Actions'].map(value => <th className='p-3' key={value}>{value}</th>)}</tr></thead><tbody>{filtered.slice((page - 1) * 10, page * 10).map(asset => <tr key={asset.id} className='border-b'><td className='p-3'>{asset.vehicleNumber}</td><td className='p-3'>{asset.category ?? 'Needs category'}</td><td className='p-3'>{asset.purchaseDate ?? '—'}</td><td className='p-3'>{asset.age ?? '—'}</td><td className='p-3'>{asset.location ?? '—'}</td><td className='p-3'><button className='mr-3 text-blue-700' onClick={() => { setEditing(asset); setFormOpen(true); }}>Edit</button><button className='text-red-700' onClick={() => remove(asset)}>Delete</button></td></tr>)}</tbody></table></div>
    {!filtered.length && <p className='p-6 text-center text-gray-500'>No vehicles found.</p>}
    <div className='mt-4 flex items-center justify-end gap-3'><button disabled={page <= 1} onClick={() => setPage(page - 1)}>Previous</button><span>Page {page} of {count}</span><button disabled={page >= count} onClick={() => setPage(page + 1)}>Next</button></div>
    {formOpen && <div className='fixed inset-0 z-50 flex justify-end bg-black/30' onClick={() => setFormOpen(false)}><div className='h-full w-full max-w-md overflow-y-auto bg-white p-6 shadow-xl' onClick={event => event.stopPropagation()}><h3 className='mb-5 text-lg font-semibold'>{editing ? 'Edit vehicle' : 'Add vehicle'}</h3><AssetForm asset={editing ?? undefined} onCancel={() => setFormOpen(false)} onSaved={() => { setFormOpen(false); refresh(); }} /></div></div>}
  </div>;
}
