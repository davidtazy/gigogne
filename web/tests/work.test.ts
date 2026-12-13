/** Scénarios d'acceptation de la description des travaux (`features/travaux.feature`). */
import { expect, test } from 'vitest'
import feature from '../features/travaux.feature?raw'
import type { PageSummary } from '../src/page-data'
import { checkScenarios, component, domain, open, page } from './support'

const invoicing = domain('Facturation', 'modified', [component('Facture', 'modified')])
const share = { used: 1, limit: 3 }
const budget = { domains: share, components: share, scenarios: share }
const before = (work?: string[]) =>
  open({ ...page([invoicing]), plan: { goals: ['Facturer la TVA'], work, budget } })
const after = (summary?: PageSummary) => open({ ...page([invoicing]), summary })
const shown = (root: HTMLElement) => root.querySelector<HTMLElement>('[data-work]')
const items = (root: HTMLElement) => [...shown(root)!.querySelectorAll('li')].map((item) => item.textContent)

checkScenarios(feature, {
  'RENDERING-59': () => {
    const root = before(['Ajouter la TVA', 'Afficher le total'])

    expect(root.querySelector('.goal')!.nextElementSibling).toBe(shown(root))
    expect(shown(root)!.querySelector('h2')!.textContent).toBe("Ce que l'agent va faire")
    expect(items(root)).toEqual(['Ajouter la TVA', 'Afficher le total'])
  },

  'RENDERING-60': () => {
    const root = after({ goals: ['Facturer la TVA'], done: ['La TVA est calculée'], not_done: [] })

    expect(root.querySelector('header')!.textContent).toContain('Facturer la TVA')
    expect(shown(root)!.querySelector('h2')!.textContent).toBe("Ce que l'agent dit avoir fait")
    expect(items(root)).toEqual(['La TVA est calculée'])
    expect(shown(root)!.textContent).toContain("Écrit par l'agent, non vérifié par Gigogne")
    expect(shown(root)!.textContent).not.toContain('Pas fait')
  },

  'RENDERING-61': () => {
    const root = after({ goals: ['Facturer la TVA'], done: [], not_done: [] })

    expect(shown(root)!.textContent).toContain("L'agent n'a pas décrit ce qu'il a fait")
    expect(shown(root)!.textContent).not.toContain('non vérifié')
  },
})

test("ce qui n'a pas été fait se lit à part", () => {
  const root = after({ goals: [], done: ['La TVA'], not_done: ['Les anciennes factures'] })

  expect(shown(root)!.querySelector('h3')!.textContent).toBe("Pas fait, d'après l'agent")
  expect(items(root)).toEqual(['La TVA', 'Les anciennes factures'])
})

test('une description illisible est signalée, pas prise pour une absence', () => {
  const unreadable = '.gigogne/summaries/vat.json (champ inconnu)'
  const root = after({ goals: [], done: [], not_done: [], unreadable })

  expect(shown(root)!.textContent).toContain(`Description illisible : ${unreadable}`)
  expect(shown(root)!.textContent).not.toContain("n'a pas décrit")
})

test('sans description, ni le plan ni des données plus anciennes ne montrent de titre vide', () => {
  expect(shown(before())).toBeNull()
  expect(shown(after())).toBeNull()
})
