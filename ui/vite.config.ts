import { fileURLToPath, URL } from 'node:url'

import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import vueDevTools from 'vite-plugin-vue-devtools'

// https://vite.dev/config/
export default defineConfig({
  plugins: [
    vue(),
    vueDevTools(),
  ],
  resolve: {
    alias: {
      '@': fileURLToPath(new URL('./src', import.meta.url)),
    },
  },
  base: './',
  server: {
    // In dev, the page is served by Vite instead of a Freenet node,
    // so forward the API requests to the local node
    proxy: {
      '/v1': { target: 'ws://127.0.0.1:7509', ws: true },
    },
  },
})
