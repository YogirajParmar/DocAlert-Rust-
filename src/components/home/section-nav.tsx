import { useState } from 'react';

export type HomeSection = 'documents' | 'assets';

function SectionIcon({ section }: { section: HomeSection }) {
  return <svg className='h-5 w-5 shrink-0' fill='none' stroke='currentColor' strokeWidth={1.8} viewBox='0 0 24 24' aria-hidden='true'>
    {section === 'documents'
      ? <path strokeLinecap='round' strokeLinejoin='round' d='M7 3.75h7l4 4V20.25H7A2.25 2.25 0 0 1 4.75 18V6A2.25 2.25 0 0 1 7 3.75Zm7 0V8h4M8 12h7M8 16h7' />
      : <><path strokeLinecap='round' strokeLinejoin='round' d='M4 8.5 5.5 5h13L20 8.5v9H4v-9Zm0 2h16M7 17.5v2m10-2v2' /><circle cx='7.5' cy='14' r='1' /><circle cx='16.5' cy='14' r='1' /></>}
  </svg>;
}

export function SectionNav({ section, onChange }: { section: HomeSection; onChange: (section: HomeSection) => void }) {
  const [collapsed, setCollapsed] = useState(false);
  return <aside className={`shrink-0 border-r border-gray-200 bg-white transition-[width] duration-200 ${collapsed ? 'w-16' : 'w-60'}`}>
    <nav aria-label='Main sections' className='sticky top-16 p-2'>
      <div className={`mb-4 flex ${collapsed ? 'justify-center' : 'justify-end'}`}>
        <button type='button' aria-label={collapsed ? 'Expand sidebar' : 'Collapse sidebar'} aria-expanded={!collapsed}
          className='rounded-lg p-2 text-gray-600 hover:bg-gray-100 focus:outline-none focus:ring-2 focus:ring-blue-500' onClick={() => setCollapsed(value => !value)}>
          <svg className='h-5 w-5' fill='none' stroke='currentColor' strokeWidth={2} viewBox='0 0 24 24' aria-hidden='true'>
            <path strokeLinecap='round' strokeLinejoin='round' d={collapsed ? 'M9 5l7 7-7 7' : 'M15 5l-7 7 7 7'} />
          </svg>
        </button>
      </div>
      {(['documents', 'assets'] as const).map(item => <button type='button' key={item} title={collapsed ? (item === 'documents' ? 'Document Management' : 'Asset Management') : undefined}
        aria-label={item === 'documents' ? 'Document Management' : 'Asset Management'} aria-current={section === item ? 'page' : undefined}
        onClick={() => onChange(item)}
        className={`mb-1 flex w-full items-center rounded-lg px-3 py-3 text-sm font-medium transition-colors ${collapsed ? 'justify-center' : 'gap-3'} ${section === item ? 'bg-blue-50 text-blue-700' : 'text-gray-700 hover:bg-gray-100'}`}>
        <SectionIcon section={item} />
        {!collapsed && <span className='whitespace-nowrap'>{item === 'documents' ? 'Document Management' : 'Asset Management'}</span>}
      </button>)}
    </nav>
  </aside>;
}
