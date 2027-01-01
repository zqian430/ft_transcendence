import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

// dev server only: send API calls to nginx (the Docker stack must be running)
const nginx = {
  target: 'https://localhost:8443',
  // accept our self-signed certificate
  secure: false,
}

// https://vite.dev/config/
export default defineConfig(({ command }) => ({
  plugins: [react(), tailwindcss()],
  // build: nginx serves the built files under /web/, next to the game
  // dev server: pages are at the root, so /stats is the same URL as in production
  base: command === 'build' ? '/web/' : '/',
  build: {
    rolldownOptions: {
      // two entry points: our pages, and the login popup of the game page
      input: { main: 'index.html', popup: 'src/popup.tsx' },
      output: {
        // the game page links popup.js by name: no hash in it
        entryFileNames: (chunk) => (chunk.name === 'popup' ? 'assets/popup.js' : 'assets/[name]-[hash].js'),
      },
    },
  },
  server: {
    proxy: {
      // the final / matters: /api-tests and /status are React pages
      '/api/': nginx,
      '/status/': nginx,
      '/ws/': { ...nginx, ws: true },
    },
  },
}))
