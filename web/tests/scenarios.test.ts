/** Scénarios d'acceptation de l'architecture sur la page (`features/page.feature`). */
import { expect } from 'vitest'
import { nextTick } from 'vue'
import feature from '../features/page.feature?raw'
import { box, checkScenarios, component, domain, open, page } from './support'

const modifiedInvoice = component('Facture', 'modified', { modified: ['src/billing/total.rs'] })

checkScenarios(feature, {
  'RENDERING-4': () => {
    const core = component('Noyau', 'unchanged')
    const root = open(page([domain('Facturation', 'modified', [modifiedInvoice, core])]))

    expect(box(root, 'Facture').dataset.status).toBe('modified')
    expect(box(root, 'Facture').textContent).toContain('modifié')
    expect(box(root, 'Noyau').dataset.status).toBe('unchanged')
    expect(box(root, 'Noyau').textContent).not.toContain('modifié')
  },

  'RENDERING-5': async () => {
    const root = open(page([domain('Facturation', 'modified', [modifiedInvoice])]))
    expect(root.textContent).not.toContain('total.rs')

    box(root, 'Facture').querySelector('button')!.click()
    await nextTick()

    const file = box(root, 'Facture').querySelector('li')!
    expect(file.textContent).toContain('total.rs')
    expect(file.textContent).toContain('modifié')
  },

  'RENDERING-6': () => {
    const mail = domain('Courrier', 'unchanged', [component('Envoi', 'unchanged')])
    const root = open(page([mail]))

    expect(box(root, 'Courrier').textContent).toContain('Courrier')
    expect(root.textContent).not.toContain('Envoi')
  },

  'RENDERING-7': () => {
    const script = component('sauvegarde', 'modified', { modified: ['backup.sh'] })
    const root = open(page([domain('sauvegarde', 'modified', [script])]))

    expect(root.querySelectorAll('[data-box]')).toHaveLength(1)
    expect(box(root, 'sauvegarde').dataset.status).toBe('modified')
  },

  'RENDERING-8': () => {
    const root = open(page([], { deleted: ['notes.txt'] }))

    const unmapped = root.querySelector('[data-unmapped]')
    expect(unmapped?.textContent).toContain('notes.txt')
    expect(unmapped?.textContent).toContain('supprimé')
  },
})
