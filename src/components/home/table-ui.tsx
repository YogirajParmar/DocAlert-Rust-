export const tableUi = {
  card: 'bg-white p-6 rounded-xl shadow-lg w-full max-w-7xl',
  frame: 'overflow-hidden rounded-xl shadow-sm border border-gray-200 bg-white',
  header: 'bg-gradient-to-r from-blue-50 to-indigo-50 border-b border-gray-200',
  headingCell: 'px-6 py-4 text-left text-xs font-semibold text-gray-600 uppercase tracking-wider',
  row: 'hover:bg-gray-50 transition-colors duration-150',
  cell: 'px-6 py-4 whitespace-nowrap text-sm text-gray-600',
  primaryCell: 'px-6 py-4 whitespace-nowrap text-sm font-medium text-gray-900',
  actionCell: 'px-6 py-4 whitespace-nowrap text-sm font-medium',
  pageButton: 'inline-flex items-center px-3 py-2 text-sm font-medium text-gray-500 bg-white border border-gray-300 rounded-lg hover:bg-gray-50 hover:text-gray-700 disabled:opacity-50 disabled:cursor-not-allowed transition-colors duration-150',
};

export function TableActionButton({ kind, onClick }: { kind: 'update' | 'delete'; onClick: () => void }) {
  const update = kind === 'update';
  return <button type='button' onClick={onClick}
    className={`inline-flex items-center px-3 py-1.5 border border-transparent text-xs font-medium rounded-md text-white transition-colors duration-150 focus:outline-none focus:ring-2 focus:ring-offset-2 ${update ? 'bg-blue-600 hover:bg-blue-700 focus:ring-blue-500' : 'bg-red-600 hover:bg-red-700 focus:ring-red-500'}`}>
    <svg className='w-3 h-3 mr-1' fill='none' stroke='currentColor' viewBox='0 0 24 24' aria-hidden='true'>
      {update ? <path strokeLinecap='round' strokeLinejoin='round' strokeWidth={2} d='M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z' />
        : <path strokeLinecap='round' strokeLinejoin='round' strokeWidth={2} d='M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16' />}
    </svg>
    {update ? 'Update' : 'Delete'}
  </button>;
}
