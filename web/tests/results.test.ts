/** Scénarios d'acceptation des résultats de tests sur la page (`features/resultats.feature`). */
import { expect, test } from 'vitest'
import feature from '../features/resultats.feature?raw'
import { testSummary, type Outcome, type PageData, type PageResults } from '../src/page-data'
import { box, checkScenarios, component, domain, open, page } from './support'

const script = domain('sauvegarde', 'modified', [component('sauvegarde', 'modified')])
const noResults: PageResults = { regressions: [], outdated: [] }

/** Une évolution qui ajoute des scénarios, un par résultat. Le premier est « PANIER-1 ». */
function added(outcomes: (Outcome | undefined)[], results?: PageResults): PageData {
  const scenarios = outcomes.map((outcome, rank) => ({
    id: `PANIER-${rank + 1}`,
    title: 'Payer',
    status: 'added' as const,
    outcome,
    lines: [{ status: 'added' as const, text: 'Quand je paie' }],
  }))
  return {
    ...page([script]),
    scenarios: { features: [{ name: 'Panier', scenarios }], unreadable: [] },
    results,
  }
}

const delivery = { id: 'LIVRAISON-1', title: 'Livrer', feature: 'Livraison', lines: ['Quand je livre'] }

checkScenarios(feature, {
  'RENDERING-25': () => {
    const root = open(added(['failed'], noResults))

    expect(box(root, 'Payer').textContent).toContain('échoué')
    expect(box(root, 'Payer').textContent).toContain('Quand je paie')
  },

  'RENDERING-26': () => {
    const root = open({ ...page([script]), results: { ...noResults, regressions: [delivery] } })

    const alert = root.querySelector('[data-regressions]')
    expect(alert?.textContent).toContain('Régression')
    expect(alert?.textContent).toContain('LIVRAISON-1')
  },

  'RENDERING-27': () => {
    const root = open(added(['passed'], noResults))

    expect(box(root, 'Payer').textContent).toContain('réussi')
  },

  'RENDERING-28': () => {
    const outdated = [{ report: 'rapport.xml', file: 'src/total.rs' }]
    const root = open(added(['outdated'], { ...noResults, outdated }))

    expect(box(root, 'Payer').textContent).toContain('à relancer')
    expect(root.querySelector('[data-outdated]')?.textContent).toContain('src/total.rs')
  },

  'RENDERING-29': () => {
    const root = open(added([undefined]))

    expect(root.querySelector('header')?.textContent).toContain('aucun résultat fourni')
    expect(box(root, 'Payer').textContent).not.toMatch(/réussi|échoué|testé|relancer/)
  },
})

test('le résumé des tests commence par ce qui doit alerter', () => {
  const regressions = [delivery, delivery]
  const all = added(['passed', 'untested', 'failed', 'outdated', 'passed'], {
    ...noResults,
    regressions,
  })
  expect(testSummary(all)).toBe('1 échoué, 2 régressions, 1 à relancer, 1 non testé, 2 réussis')
})

test("le résumé n'affirme rien de trop quand aucun scénario n'a changé", () => {
  const unchanged = page([script])
  expect(testSummary(unchanged)).toBe('')
  expect(testSummary({ ...unchanged, results: noResults })).toBe('aucun scénario en échec')
  const outdated = [{ report: 'r.xml', file: 'a.ts' }]
  expect(testSummary({ ...unchanged, results: { ...noResults, outdated } })).toBe('à relancer')
})
