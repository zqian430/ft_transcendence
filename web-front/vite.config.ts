import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

// https://vite.dev/config/
export default defineConfig(({ command }) => ({
  plugins: [react()],
  // build: nginx serves the built files under /web/, next to the game
  // dev server: pages are at the root, so /stats is the same URL as in production
  base: command === 'build' ? '/web/' : '/',
  server: {
    proxy: {
      // dev server only: send API calls to nginx (the Docker stack must be running)
      '/api': {
        target: 'https://localhost:8443',
        // accept our self-signed certificate
        secure: false,
      },
    },
  },
}))
