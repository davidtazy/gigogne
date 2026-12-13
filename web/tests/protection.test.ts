/** Scénarios d'acceptation de la protection des composants (`features/protection.feature`). */
import { expect, test } from 'vitest'
import feature from '../features/protection.feature?raw'
import type { LinkedScenario, Outcome } from '../src/page-data'
import { box, checkScenarios, component, domain, open, page } from './support'

const linked = (count: number, status: LinkedScenario['status'], outcome?: Outcome): LinkedScenario[] =>
  Array.from({ length: count }, (_, i) => ({ id: `${status}-${i + 1}`, title: `Cas ${i + 1}`, status, outcome }))

/** Un composant modifié, relié à ces scénarios. */
const after = (name: string, protection?: LinkedScenario[], unlinked?: boolean) =>
  open({
    ...page([
      domain('Pilotage', 'modified', [
        { ...component(name, 'modified', { modified: ['a.py'] }), protection },
        component('Autre', 'unchanged'),
      ]),
    ]),
    unlinked,
  })
const shown = (root: HTMLElement, name: string) => box(root, name).querySelector('[data-protection]')
const header = (root: HTMLElement) => root.querySelector('header [data-unprotected]')

checkScenarios(feature, {
  'RENDERING-57': () => {
    const scenarios = [...linked(4, 'unchanged', 'passed'), ...linked(5, 'added', 'passed')]
    const root = after('Machine à états', scenarios)

    expect(shown(root, 'Machine à états')!.textContent).toContain('4 existants réussis, 5 nouveaux réussis')
    expect(header(root)!.classList).not.toContain('alert')
  },

  'RENDERING-58': () => {
    const root = after('Règles de décision', [])

    expect(header(root)!.classList).toContain('alert')
    expect(header(root)!.textContent).toMatch(/modifié sans protection.*Pilotage \/ Règles de décision/)
    expect(shown(root, 'Règles de décision')!.textContent).toContain('aucun scénario relié')
  },
})

test('un scénario relié qui ne réussit pas se voit', () => {
  const scenarios = [...linked(3, 'unchanged', 'passed'), ...linked(1, 'unchanged', 'failed')]
  const root = after('A', [...scenarios, ...linked(1, 'modified', 'passed')])
  expect(shown(root, 'A')!.textContent).toContain('3 existants réussis sur 4, 1 modifié réussi')
  expect(shown(root, 'A')!.classList).toContain('missing')
})

test('sans résultat de test, la page compte les scénarios sans dire qu’ils réussissent', () => {
  const root = after('A', [...linked(1, 'unchanged'), ...linked(2, 'added')])
  expect(shown(root, 'A')!.textContent).toContain('1 existant, 2 nouveaux')
  expect(shown(root, 'A')!.textContent).not.toContain('réussi')
})

test('la page nomme les scénarios reliés', () => {
  expect(shown(after('A', linked(1, 'added', 'passed')), 'A')!.querySelector('li')!.textContent).toContain(
    'added-1 Cas 1',
  )
})

test('si aucun scénario n’est relié, la page dit une seule fois que la protection est inconnue', () => {
  const root = after('A', undefined, true)
  expect(header(root)!.textContent).toContain('inconnue')
  expect(shown(root, 'A')).toBeNull()
})

test('la page rappelle que les liens sont déclarés, pas mesurés', () => {
  expect(header(after('A', linked(1, 'added', 'passed')))!.textContent).toContain('déclarés, pas mesurés')
})

test('sans composant concerné, la page ne parle pas de protection', () => {
  expect(header(after('A'))).toBeNull()
})
