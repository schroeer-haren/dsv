import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { DateiAuswahl } from './DateiAuswahl';
import { lies } from './lesen';
import { liesImWorker } from './lesenImWorker';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <DateiAuswahl titel="Unmittelbar" lies={lies} />
    <DateiAuswahl titel="Im Worker" lies={liesImWorker} />
  </StrictMode>,
);
