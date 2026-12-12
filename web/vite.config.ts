import vue from '@vitejs/plugin-vue'
import type { Plugin } from 'vite'
import { defineConfig } from 'vitest/config'

/** Écrit le code et le style dans la page, pour qu'elle tienne en un seul fichier. */
function singleFile(): Plugin {
  return {
    name: 'gigogne-single-file',
    enforce: 'post',
    generateBundle(_options, bundle) {
      const page = bundle['index.html']
      if (page?.type !== 'asset') throw new Error('index.html absent de la compilation')
      let html = String(page.source)
      for (const [name, output] of Object.entries(bundle)) {
        if (output === page) continue
        if (output.type === 'asset' && !name.endsWith('.css')) {
          throw new Error(`${name} : importe cette image avec « ?inline » pour l'écrire dans la page`)
        }
        const inline =
          output.type === 'chunk'
            ? `<script type="module">${output.code.trim().replaceAll('</script', '<\\/script')}</script>`
            : `<style>${String(output.source).trim()}</style>`
        const reference =
          output.type === 'chunk'
            ? new RegExp(`<script[^>]*src="/${name}"[^>]*></script>`)
            : new RegExp(`<link[^>]*href="/${name}"[^>]*>`)
        if (!reference.test(html)) throw new Error(`${name} ne peut pas être écrit dans la page`)
        // Une fonction, car le code peut contenir des motifs de remplacement comme « $& ».
        html = html.replace(reference, () => inline)
        delete bundle[name]
      }
      page.source = html
    },
  }
}

export default defineConfig({
  plugins: [vue(), singleFile()],
  build: { modulePreload: false },
  test: { environment: 'jsdom' },
})
