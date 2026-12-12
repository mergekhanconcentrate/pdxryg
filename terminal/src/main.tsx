// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { AppErrorBoundary } from '@/components/shared/app-error-boundary';
import { RootLayout } from './root-layout';
import '@/styles/globals.css';

const rootEl = document.getElementById('root');
if (!rootEl) {
  throw new Error('Root element #root not found in document.');
}

createRoot(rootEl).render(
  <StrictMode>
    <AppErrorBoundary>
      <RootLayout />
    </AppErrorBoundary>
  </StrictMode>,
);
