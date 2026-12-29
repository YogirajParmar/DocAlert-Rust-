import { useCallback, useEffect, useState } from 'react';
import toast from 'react-hot-toast';
import { tauriInvoke } from '../../lib/tauri';
import { AssetForm } from './asset-form';
import { formatDate } from './table';
import { TableActionButton, tableUi } from './table-ui';
import type { Asset } from './types';

export function AssetPage() {
  const [assets, setAssets] = useState<Asset[]>([]);
  const [search, setSearch] = useState('');
  const [category, setCategory] = useState('');
  const [location, setLocation] = useState('');
  const [page, setPage] = useState(1);
  const [editing, setEditing] = useState<Asset | null>(null);
  const [formOpen, setFormOpen] = useState(false);
  const [deleteTarget, setDeleteTarget] = useState<Asset | null>(null);
  const [deleting, setDeleting] = useState(false);
  const refresh = useCallback(() => {
    tauriInvoke<Asset[]>('list_assets').then(setAssets).catch(error => toast.error(String(error)));
  }, []);
  useEffect(refresh, [refresh]);

  const filtered = assets.filter(asset =>
    (!search || `${asset.vehicleNumber} ${asset.category ?? ''} ${asset.location ?? ''}`.toLowerCase().includes(search.toLowerCase())) &&
    (!category || asset.category === category) && (!location || asset.location === location));
  const totalPages = Math.max(1, Math.ceil(filtered.length / 10));
  const startIndex = (page - 1) * 10;
  const currentData = filtered.slice(startIndex, startIndex + 10);
  const remove = async () => {
    if (!deleteTarget || deleting) return;
    setDeleting(true);
    try {
      await tauriInvoke('delete_asset', { id: deleteTarget.id });
      toast.success('Vehicle deleted');
      setDeleteTarget(null);
      setPage(current => Math.min(current, Math.max(1, Math.ceil((filtered.length - 1) / 10))));
      refresh();
    } catch (error) {
      toast.error(String(error));
    } finally {
      setDeleting(false);
    }
  };

  return <div className={`${tableUi.card} mx-auto font-sans`}>
    <div className='p-6'>
    <div className='mb-6 flex flex-wrap items-center justify-between gap-3'>
      <div>
        <h2 className='text-xl font-semibold text-gray-900'>Vehicles</h2>
        <p className='mt-1 text-sm text-gray-600'>Showing {filtered.length ? startIndex + 1 : 0}-{Math.min(startIndex + 10, filtered.length)} of {filtered.length} vehicles</p>
      </div>
      <div className='text-sm text-gray-500'>Page {page} of {totalPages}</div>
    </div>
    <div className='mb-6 flex flex-wrap gap-3'>
      <input aria-label='Search vehicles' placeholder='Search by vehicle number, category, or plant...'
        className='w-full max-w-md rounded-lg border border-gray-300 bg-white px-3 py-3 text-sm placeholder-gray-500 focus:border-blue-500 focus:outline-none focus:ring-2 focus:ring-blue-500'
        value={search} onChange={event => { setSearch(event.target.value); setPage(1); }} />
      <select aria-label='Filter category' className='rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm text-gray-700' value={category}
        onChange={event => { setCategory(event.target.value); setPage(1); }}>
        <option value=''>All categories</option>
        {[...new Set(assets.map(asset => asset.category).filter((value): value is string => !!value))].sort().map(value => <option key={value}>{value}</option>)}
      </select>
      <select aria-label='Filter plant' className='rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm text-gray-700' value={location}
        onChange={event => { setLocation(event.target.value); setPage(1); }}>
        <option value=''>All plants</option>
        {[...new Set(assets.map(asset => asset.location).filter((value): value is string => !!value))].sort().map(value => <option key={value}>{value}</option>)}
      </select>
    </div>
    <div className={tableUi.frame}>
      <div className='overflow-x-auto'>
        <table className='w-full'>
          <thead className={tableUi.header}><tr>
            {['Vehicle number', 'Category', 'Purchase date', 'Age', 'Current plant/location', 'Actions'].map(value =>
              <th className={tableUi.headingCell} key={value}>{value}</th>)}
          </tr></thead>
          <tbody className='divide-y divide-gray-200 bg-white'>
            {currentData.map(asset => <tr key={asset.id} className={tableUi.row}>
              <td className={tableUi.primaryCell}>{asset.vehicleNumber}</td>
              <td className={tableUi.cell}>{asset.category ?? 'Needs category'}</td>
              <td className={tableUi.cell}>{asset.purchaseDate ? formatDate(asset.purchaseDate) : '—'}</td>
              <td className={tableUi.cell}>{asset.age ?? '—'}</td>
              <td className={tableUi.cell}>{asset.location ?? '—'}</td>
              <td className={tableUi.actionCell}><div className='flex space-x-2'>
                <TableActionButton kind='update' onClick={() => { setEditing(asset); setFormOpen(true); }} />
                <TableActionButton kind='delete' onClick={() => setDeleteTarget(asset)} />
              </div></td>
            </tr>)}
          </tbody>
        </table>
      </div>
      {!filtered.length && <p className='px-6 py-12 text-center text-sm text-gray-500'>No vehicles found.</p>}
    </div>
    {totalPages > 1 && <div className='mt-6 flex items-center justify-end space-x-2'>
      <button type='button' className={tableUi.pageButton} disabled={page === 1} onClick={() => setPage(page - 1)}>Previous</button>
      <span className='px-2 text-sm text-gray-600'>Page {page} of {totalPages}</span>
      <button type='button' className={tableUi.pageButton} disabled={page === totalPages} onClick={() => setPage(page + 1)}>Next</button>
    </div>}
    </div>
    <button type='button' title='Add vehicle' aria-label='Add vehicle' className='fixed bottom-8 right-8 z-30 flex h-15 w-15 items-center justify-center rounded-full bg-black text-3xl font-bold text-white shadow-lg hover:bg-gray-800'
      onClick={() => { setEditing(null); setFormOpen(true); }}>+</button>
    {formOpen && <div className='fixed inset-0 z-40 bg-black/20' onClick={() => setFormOpen(false)}>
      <div className='absolute right-0 top-0 h-full w-full max-w-[400px] bg-white shadow-2xl' onClick={event => event.stopPropagation()}>
        <div className='flex items-center justify-between border-b px-4 py-5'>
          <h3 className='text-lg font-semibold text-gray-900'>{editing ? 'Update Vehicle' : 'Add Vehicle'}</h3>
          <button type='button' aria-label='Close vehicle form' className='text-gray-600 hover:text-gray-900' onClick={() => setFormOpen(false)}>✕</button>
        </div>
        <div className='h-[calc(100%-72px)] overflow-y-auto p-6'><AssetForm key={editing?.id ?? 'new'} asset={editing ?? undefined}
          onCancel={() => setFormOpen(false)} onSaved={() => { setFormOpen(false); refresh(); }} /></div>
      </div>
    </div>}
    {deleteTarget && <div className='fixed inset-0 z-50 flex items-start justify-center bg-black/20 p-4'>
      <div role='alertdialog' aria-labelledby='delete-asset-title' className='mt-2 w-full max-w-md rounded-lg bg-white shadow-xl'>
        <div className='px-6 py-4'>
          <h3 id='delete-asset-title' className='mb-4 text-lg font-medium text-gray-900'>Delete Vehicle</h3>
          <p className='mb-2 text-sm text-gray-500'>Are you sure you want to delete this vehicle? This action cannot be undone.</p>
          <p className='mb-6 text-sm font-medium text-gray-700'>Vehicle: {deleteTarget.vehicleNumber}</p>
          <div className='flex justify-end space-x-3'>
            <button type='button' className='rounded-md border border-gray-300 bg-white px-4 py-2 text-sm font-medium text-gray-700 hover:bg-gray-50' onClick={() => setDeleteTarget(null)}>Cancel</button>
            <button type='button' disabled={deleting} className='rounded-md bg-red-600 px-4 py-2 text-sm font-medium text-white hover:bg-red-700 disabled:opacity-50' onClick={remove}>{deleting ? 'Deleting...' : 'Delete'}</button>
          </div>
        </div>
      </div>
    </div>}
  </div>;
}
