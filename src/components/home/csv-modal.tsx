import { useState } from 'react';
import toast from 'react-hot-toast';
import { tauriInvoke } from '../../lib/tauri';

type Tab = 'export' | 'import';
type FilterKey = keyof ExportFilters;

interface ExportFilters {
  vehicleNumber: string;
  vehicleType: string;
  documentType: string;
  issueDateFrom: string;
  issueDateTo: string;
  expirationDateFrom: string;
  expirationDateTo: string;
}

interface ImportResult {
  inserted: number;
  skipped: number;
  errors: Array<{ row: number; issues: string[] }>;
}

const emptyFilters: ExportFilters = {
  vehicleNumber: '', vehicleType: '', documentType: '',
  issueDateFrom: '', issueDateTo: '', expirationDateFrom: '', expirationDateTo: '',
};

const fields: Array<{ key: FilterKey; label: string; type: 'text' | 'date' }> = [
  { key: 'vehicleNumber', label: 'Vehicle number', type: 'text' },
  { key: 'vehicleType', label: 'Vehicle type', type: 'text' },
  { key: 'documentType', label: 'Document type', type: 'text' },
  { key: 'issueDateFrom', label: 'Issue date from', type: 'date' },
  { key: 'issueDateTo', label: 'Issue date to', type: 'date' },
  { key: 'expirationDateFrom', label: 'Expiry date from', type: 'date' },
  { key: 'expirationDateTo', label: 'Expiry date to', type: 'date' },
];

function errorMessage(error: unknown): string {
  return typeof error === 'string' ? error : error instanceof Error ? error.message : 'Please try again';
}

export function CsvModal({ initialTab, onClose, onImported }: {
  initialTab: Tab;
  onClose: () => void;
  onImported: () => void;
}) {
  const [tab, setTab] = useState<Tab>(initialTab);
  const [filters, setFilters] = useState<ExportFilters>(emptyFilters);
  const [file, setFile] = useState<File | null>(null);
  const [result, setResult] = useState<ImportResult | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  const exportCsv = async () => {
    setBusy(true);
    setError('');
    try {
      const saved = await tauriInvoke<boolean>('save_documents_csv', { filters });
      if (saved) {
        toast.success('CSV saved');
        onClose();
      }
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  };

  const importCsv = async () => {
    if (!file) return;
    setBusy(true);
    setError('');
    setResult(null);
    try {
      const csvContent = await file.text();
      const next = await tauriInvoke<ImportResult>('import_documents_csv', { csvContent });
      setResult(next);
      if (next.inserted) {
        onImported();
        toast.success(`${next.inserted} document${next.inserted === 1 ? '' : 's'} imported`);
      }
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className='fixed inset-0 z-50 flex justify-end bg-black/50' role='presentation'>
      <div className='absolute inset-0' onClick={onClose} />
      <section role='dialog' aria-modal='true' aria-label='CSV import and export'
        className='relative flex h-full w-full max-w-xl flex-col overflow-y-auto bg-white p-6 shadow-2xl'>
        <header className='flex items-center justify-between gap-4'>
          <h2 className='text-xl font-semibold'>Document CSV</h2>
          <button type='button' onClick={onClose} aria-label='Close CSV panel' className='rounded p-2 hover:bg-gray-100'>✕</button>
        </header>

        <div className='mt-5 flex gap-2 border-b border-gray-200'>
          {(['export', 'import'] as const).map((item) => (
            <button key={item} type='button' onClick={() => { setTab(item); setError(''); }}
              className={`px-4 py-2 capitalize ${tab === item ? 'border-b-2 border-black font-semibold' : 'text-gray-500'}`}>
              {item}
            </button>
          ))}
        </div>

        {tab === 'export' ? (
          <div className='mt-6 space-y-4'>
            <p className='text-sm text-gray-600'>Leave filters empty to export all active documents.</p>
            <div className='grid gap-4 sm:grid-cols-2'>
              {fields.map(({ key, label, type }) => (
                <label key={key} className='block text-sm font-medium text-gray-700'>
                  {label}
                  <input type={type} value={filters[key]}
                    onChange={(event) => setFilters((current) => ({ ...current, [key]: event.target.value }))}
                    className='mt-1 block w-full rounded-lg border border-gray-300 px-3 py-2 text-gray-900' />
                </label>
              ))}
            </div>
            <button type='button' onClick={exportCsv} disabled={busy}
              className='rounded-lg bg-black px-5 py-2.5 font-medium text-white disabled:opacity-50'>
              {busy ? 'Preparing CSV...' : 'Save CSV'}
            </button>
          </div>
        ) : (
          <div className='mt-6 space-y-4'>
            <p className='text-sm text-gray-600'>Choose a DocAlert CSV export. Imported rows belong to your signed-in account.</p>
            <input type='file' accept='.csv,text/csv' onChange={(event) => { setFile(event.target.files?.[0] ?? null); setResult(null); }}
              className='block w-full rounded-lg border border-gray-300 p-3 text-sm' />
            <button type='button' onClick={importCsv} disabled={!file || busy}
              className='rounded-lg bg-black px-5 py-2.5 font-medium text-white disabled:opacity-50'>
              {busy ? 'Importing...' : 'Import CSV'}
            </button>
            {result && (
              <div className='rounded-lg border border-gray-200 bg-gray-50 p-4 text-sm'>
                <p>{result.inserted} imported, {result.skipped} skipped.</p>
                {result.errors.length > 0 && (
                  <ul className='mt-3 max-h-48 list-disc space-y-1 overflow-y-auto pl-5 text-red-700'>
                    {result.errors.slice(0, 20).map((item) => (
                      <li key={item.row}>Row {item.row}: {item.issues.join('; ')}</li>
                    ))}
                  </ul>
                )}
              </div>
            )}
          </div>
        )}
        {error && <p role='alert' className='mt-4 rounded-lg bg-red-50 p-3 text-sm text-red-700'>{error}</p>}
      </section>
    </div>
  );
}
