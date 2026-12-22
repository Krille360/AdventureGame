import { defineConfig } from 'vite'

// Relativ bas gör att bygget fungerar i valfri undermapp, till exempel GitHub Pages.
export default defineConfig({
  base: './',
  build: { target: 'es2022', chunkSizeWarningLimit: 1200, assetsInlineLimit: file => file.endsWith('.woff2') },
})
