/** Scénarios d'acceptation des scénarios sur la page (`features/scenarios.feature`). */
import { expect } from 'vitest'
import { nextTick } from 'vue'
import feature from '../features/scenarios.feature?raw'
import type { PageData, PageLine, PageScenario } from '../src/page-data'
import { box, checkScenarios, component, domain, open, page } from './support'

const script = domain('sauvegarde', 'modified', [component('sauvegarde', 'modified')])

/** Une évolution qui change le seul scénario « PANIER-1 ». */
function withScenario(status: PageScenario['status'], lines: PageLine[]): PageData {
  const scenario = { id: 'PANIER-1', title: 'Payer', status, lines }
  return {
    ...page([script]),
    scenarios: { features: [{ name: 'Panier', scenarios: [scenario] }], unreadable: [] },
  }
}

checkScenarios(feature, {
  'RENDERING-16': () => {
    const root = open(
      withScenario('modified', [
        { status: 'unchanged', text: 'Quand je paie' },
        { status: 'removed', text: 'Alors je vois 0 €' },
        { status: 'added', text: 'Alors je vois 5 €' },
      ]),
    )

    const scenario = box(root, 'Payer')
    expect(scenario.querySelector('del')?.textContent).toContain('0 €')
    expect(scenario.querySelector('ins')?.textContent).toContain('5 €')
  },

  'RENDERING-17': () => {
    const root = open(withScenario('deleted', [{ status: 'removed', text: 'Quand je paie' }]))

    const scenario = box(root, 'Payer')
    expect(scenario.textContent).toContain('PANIER-1')
    expect(scenario.textContent).toContain('supprimé')
    expect(scenario.textContent).toContain('Quand je paie')
  },

  'RENDERING-18': async () => {
    const root = open(withScenario('added', [{ status: 'added', text: 'Quand je paie' }]))
    expect(root.textContent).not.toContain('Quand je paie')

    box(root, 'Payer').querySelector('button')!.click()
    await nextTick()

    expect(box(root, 'Payer').textContent).toContain('Quand je paie')
  },

  'RENDERING-19': () => {
    const none = { features: [], unreadable: [] }
    for (const data of [page([script]), { ...page([script]), scenarios: none }]) {
      expect(open(data).textContent).not.toMatch(/scénario/i)
    }
  },

  'RENDERING-20': () => {
    const unreadable = [{ file: 'panier.feature', reason: 'erreur vers la ligne 3' }]
    const root = open({ ...page([script]), scenarios: { features: [], unreadable } })

    const alert = root.querySelector('[data-unreadable]')
    expect(alert?.textContent).toContain('panier.feature')
    expect(alert?.textContent).toContain('erreur vers la ligne 3')
  },
})
