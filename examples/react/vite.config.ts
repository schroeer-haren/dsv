import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [react()],
  // Nur für den Worker nötig: Das Paket lädt das WebAssembly nach, und das geht in Vites
  // voreingestelltem Format für Worker nicht.
  worker: { format: 'es' },
});
