import React from 'react';
import ReactDOM from 'react-dom/client';
import App from './App';
import './App.css';
import { HashRouter } from 'react-router-dom';
import { startErrorLogging } from './lib/logging';

startErrorLogging();

ReactDOM.createRoot(document.getElementById('root') as HTMLElement).render(
  <React.StrictMode>
    <HashRouter>
      <App />
    </HashRouter>
  </React.StrictMode>,
);
