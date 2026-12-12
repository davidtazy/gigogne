import { createApp } from 'vue'
import App from './App.vue'
import type { PageData } from './page-data'
import './style.css'

/** Données écrites dans la page par Gigogne ; en développement, un exemple réel. */
async function load(): Promise<PageData | undefined> {
  const embedded = document.getElementById('gigogne-data')?.textContent
  if (embedded) return JSON.parse(embedded)
  if (import.meta.env.DEV) return (await import('../example.json')).default as PageData
  return undefined
}

const data = await load()
if (data?.version === 1) {
  createApp(App, { data }).mount('#app')
} else {
  document.getElementById('app')!.textContent = data
    ? `Cette page ne sait pas lire la version ${data.version} des données.`
    : 'Cette page ne contient aucune donnée.'
}
