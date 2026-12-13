/** Scénarios d'acceptation des écarts avec l'intention (`features/ecarts.feature`). */
import { expect, test } from 'vitest'
import feature from '../features/ecarts.feature?raw'
import type { PageGaps } from '../src/page-data'
import { checkScenarios, component, domain, open, page } from './support'

const tracking = domain('Suivi', 'modified', [component('Historique', 'modified')])
const after = (gaps?: PageGaps) => open({ ...page([tracking]), gaps })
const shown = (root: HTMLElement) => root.querySelector('header [data-gaps]')

checkScenarios(feature, {
  'RENDERING-48': () => {
    const root = after({ found: [{ kind: 'unannounced_component', name: 'Suivi / Historique' }] })

    expect(shown(root)!.textContent).toMatch(/1 écart avec l'intention.*Non annoncé.*Suivi \/ Historique/)
    expect(shown(root)!.classList).toContain('alert')
  },

  'RENDERING-49': () => {
    const root = after({ unknown: "la branche n'a pas d'intention", found: [] })

    expect(shown(root)!.textContent).toBe(
      "Écarts avec l'intention : non calculés, la branche n'a pas d'intention",
    )
  },
})

test('chaque sorte d’écart a ses mots', () => {
  const root = after({
    found: [
      { kind: 'unchanged_component', name: 'A' },
      { kind: 'unannounced_scenario', name: 'B' },
      { kind: 'missing_scenario', name: 'C' },
    ],
  })
  const lines = [...shown(root)!.querySelectorAll('li')].map((line) => line.textContent)
  expect(lines).toEqual([
    'Annoncé, inchangé : A',
    'Scénario non annoncé : B',
    'Scénario annoncé, absent : C',
  ])
})

test("sans écart, la page le dit sans alerter", () => {
  const gaps = shown(after({ found: [] }))!
  expect(gaps.textContent).toBe("Écarts avec l'intention : aucun")
  expect(gaps.classList).not.toContain('alert')
})

test("des données plus anciennes ne disent rien des écarts", () => {
  expect(shown(after())).toBeNull()
})
