import { useState, useEffect, useCallback } from 'react';
import { Link } from 'react-router-dom';
import { tauriInvoke } from '../../lib/tauri';

import { TableWithPagination } from './table';
import { UploadForm } from './upload-form';
import { AssetPage } from './asset-page';
import { WarningCards } from './warning-cards';
import { Stats } from './stats';
import { CsvModal } from './csv-modal';
import { ChangePasswordModal } from './change-password-modal';
import { UpdateControl } from './update-control';
import toast from 'react-hot-toast';
import type { Document, DocumentFormData, DocumentStats } from './types';
import type { CurrentUser } from '../../lib/current-user';
import logo from '../../assets/brand/docalert-logo.svg';

export function HomePage({ user, onLogout }: {
  user: CurrentUser;
  onLogout: () => Promise<void>;
}) {
  const [documents, setDocuments] = useState<Document[]>([]);
  const [stats, setStats] = useState<DocumentStats | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [documentError, setDocumentError] = useState<string | null>(null);
  const [isStatsLoading, setIsStatsLoading] = useState(true);
  const [statsError, setStatsError] = useState<string | null>(null);
  const [isOpen, setIsOpen] = useState(false);
  const [section, setSection] = useState<'documents' | 'assets'>('documents');
  const [isCreating, setIsCreating] = useState(false);
  const [csvTab, setCsvTab] = useState<'export' | 'import' | null>(null);
  const [showPassword, setShowPassword] = useState(false);

  const fetchDocuments = useCallback(async () => {
    try {
      setIsLoading(true);
      setDocumentError(null);
      const docs = await tauriInvoke<Document[]>('get_all_documents');
      setDocuments(docs);
    } catch {
      setDocumentError('Failed to fetch documents');
    } finally {
      setIsLoading(false);
    }
  }, []);

  const fetchStats = useCallback(async () => {
    try {
      setIsStatsLoading(true);
      setStatsError(null);
      const s = await tauriInvoke<DocumentStats>('get_document_stats');
      setStats(s);
    } catch {
      setStatsError('Failed to fetch document totals');
    } finally {
      setIsStatsLoading(false);
    }
  }, []);

  const refresh = useCallback(() => {
    fetchDocuments();
    fetchStats();
  }, [fetchDocuments, fetchStats]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  useEffect(() => {
    const remind = () => {
      tauriInvoke<{ sent: number; enabled: boolean }>('send_due_reminders').catch(() => {});
    };
    remind();
    const timer = window.setInterval(remind, 60 * 60 * 1000);
    return () => window.clearInterval(timer);
  }, []);

  const handleSubmit = async (formData: DocumentFormData, resetForm: () => void) => {
    if (isCreating) return;
    try {
      setIsCreating(true);
      await tauriInvoke('create_document', {
        payload: {
          assetId: formData.assetId,
          vehicleNumber: formData.vehicleNumber,
          vehicleType: formData.vehicleType,
          issueDate: formData.issueDate,
          expirationDate: formData.expirationDate,
          documentType: formData.documentType || null,
        },
      });

      resetForm();
      setIsOpen(false);
      toast.success('Document uploaded!');
      refresh();
    } catch (error) {
      toast.error(String(error));
    } finally {
      setIsCreating(false);
    }
  };

  const expiringDocuments = documents.filter((document) => {
    const expDate = new Date(document.expirationDate);
    const daysToExpire = Math.ceil(
      (expDate.getTime() - Date.now()) / (1000 * 60 * 60 * 24)
    );
    return daysToExpire <= 30 && daysToExpire > 0;
  });

  const handleLogout = async () => {
    try {
      await onLogout();
    } catch {
      toast.error('Unable to sign out');
    }
  };

  return (
    <div>
      {/* Navbar */}
      <div>
        <nav className='bg-black text-white border-gray-200 dark:bg-gray-900 dark:border-gray-700 mb-5'>
          <div className='max-w-screen-xl mx-auto px-4 py-3 flex items-center justify-between'>
            <Link
              to='/home'
              className='flex items-center space-x-3 rtl:space-x-reverse'
            >
              <img src={logo} alt='' className='w-9 h-9 object-contain' />
              <span className='self-center text-2xl font-semibold whitespace-nowrap dark:text-white'>
                DocAlert
              </span>
            </Link>

            <div className='flex items-center space-x-4'>
              <p className='dark:text-gray-300'>Welcome back, {user.firstName}</p>
              <div className='w-10 h-10 overflow-hidden bg-gray-100 rounded-full dark:bg-gray-600 flex items-center justify-center'>
                <svg
                  className='w-8 h-8 text-gray-400'
                  fill='currentColor'
                  viewBox='0 0 20 20'
                  xmlns='http://www.w3.org/2000/svg'
                >
                  <path
                    fillRule='evenodd'
                    d='M10 9a3 3 0 100-6 3 3 0 000 6zm-7 9a7 7 0 1114 0H3z'
                    clipRule='evenodd'
                  ></path>
                </svg>
              </div>
              <button
                type='button'
                onClick={() => setShowPassword(true)}
                className='rounded-lg border border-gray-600 px-3 py-1.5 text-sm text-white hover:bg-gray-800'
              >
                Change password
              </button>
              <button
                type='button'
                onClick={handleLogout}
                className='rounded-lg border border-gray-600 px-3 py-1.5 text-sm text-white hover:bg-gray-800'
              >
                Sign out
              </button>
            </div>
          </div>
        </nav>
      </div>

      <div className='mx-auto max-w-7xl px-4 flex gap-3'><button className={`rounded-lg px-4 py-2 ${section === 'documents' ? 'bg-black text-white' : 'bg-white'}`} onClick={() => setSection('documents')}>Document Management</button><button className={`rounded-lg px-4 py-2 ${section === 'assets' ? 'bg-black text-white' : 'bg-white'}`} onClick={() => setSection('assets')}>Asset Management</button></div>
      {section === 'assets' ? <div className='bg-gray-50 p-4 pb-20'><AssetPage /></div> : <div className='p-4 bg-gray-50 font-sans pb-20'>
        <div className='w-full max-w-7xl mx-auto'>
          {isStatsLoading && <p>Loading stats...</p>}
          {!isStatsLoading && statsError && (
            <div role='alert' className='rounded-lg bg-white p-4 text-red-700'>
              {statsError}{' '}
              <button type='button' onClick={fetchStats} className='underline'>Retry</button>
            </div>
          )}
          {!isStatsLoading && !statsError && stats && (
            <Stats
              totalDocuments={stats.totalDocuments}
              expiredDocs={stats.expiredDocs}
              expiringThisMonth={stats.expiringThisMonth}
            />
          )}
        </div>

        {/* Expiring Documents */}
        <div className='w-full max-w-7xl px-6 py-3 mx-auto my-5 shadow-lg rounded-xl'>
          <WarningCards documents={expiringDocuments} />
        </div>

        <div className='flex flex-col items-center'>
          {/* Document table with pagination */}
          <div className='bg-white p-6 rounded-xl shadow-lg w-full max-w-7xl'>
            {isLoading && (
              <div className='text-center py-4 text-blue-600'>
                <p>Loading documents...</p>
              </div>
            )}

            {!isLoading && documentError && (
              <div role='alert' className='p-6 text-center text-red-700'>
                <p>{documentError}</p>
                <button type='button' onClick={refresh} className='mt-3 rounded-lg bg-black px-4 py-2 text-white'>Retry</button>
              </div>
            )}

            {!isLoading && !documentError && (
              <TableWithPagination
                data={documents}
                onRefresh={refresh}
              />
            )}
          </div>
          <div className='mt-3 flex w-full max-w-7xl justify-end gap-3'>
            <button type='button' onClick={() => setCsvTab('export')}
              className='rounded-lg bg-gray-900 px-4 py-2 text-sm font-medium text-white'>Export CSV</button>
            <button type='button' onClick={() => setCsvTab('import')}
              className='rounded-lg border border-gray-300 bg-white px-4 py-2 text-sm font-medium text-gray-900'>Import CSV</button>
          </div>
          {/* Floating Action Button */}
          <button
            onClick={() => setIsOpen(true)}
            className='fixed bottom-8  right-8 bg-black hover:bg-black-700 text-white rounded-full w-15 h-15 flex items-center justify-center shadow-lg transition-all z-50'
          >
            <span className='text-3xl font-bold'>+</span>
          </button>
          {/* Slide-in Drawer */}
          <div
            className={`fixed top-0 right-0 h-full w-[400px] bg-white shadow-2xl transform transition-transform duration-300 ease-in-out z-40
        ${isOpen ? 'translate-x-0' : 'translate-x-full'}`}
          >
            {/* Header */}
            <div className='flex justify-between items-center px-4 border-b'>
              <h2 className='text-lg font-semibold pt-6'>Upload Document</h2>
              <button
                onClick={() => setIsOpen(false)}
                className='text-gray-600 hover:text-gray-900'
              >
                ✕
              </button>
            </div>

            {/* Form Content */}
            <div className='p-4 overflow-y-auto h-full'>
              <UploadForm handleFormSubmit={handleSubmit} isSubmitting={isCreating} />
            </div>
          </div>
          {/* Backdrop */}
          {isOpen && (
            <div
              onClick={() => setIsOpen(false)}
              className='fixed inset-0 z-30'
            ></div>
          )}
        </div>
      </div>}
      <UpdateControl />
      {csvTab && <CsvModal initialTab={csvTab} onClose={() => setCsvTab(null)} onImported={refresh} />}
      {showPassword && <ChangePasswordModal onClose={() => setShowPassword(false)} />}
    </div>
  );
}
