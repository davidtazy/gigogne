/** Scénarios d'acceptation de la non-régression (`features/non-regression.feature`). */
import { expect, test } from 'vitest'
import feature from '../features/non-regression.feature?raw'
import type { PageExisting } from '../src/page-data'
import { checkScenarios, component, domain, open, page } from './support'

const heating = domain('Pilotage', 'modified', [component('Boucle', 'modified')])
const all: PageExisting = { total: 12, passed: 12, untested: [], test_changed: [] }
const after = (existing?: PageExisting) =>
  open({ ...page([heating]), results: { regressions: [], outdated: [], existing } })
const shown = (root: HTMLElement) => root.querySelector('header [data-existing]')
const named = (count: number) =>
  Array.from({ length: count }, (_, i) => ({ id: `CHAUFFE-${i + 1}`, title: `Cas ${i + 1}` }))
const changed = (shared: boolean) => named(1).map((scenario) => ({ ...scenario, shared }))

checkScenarios(feature, {
  'RENDERING-54': () => {
    const root = after(all)

    expect(shown(root)!.textContent).toBe('Non-régression : 12 comportements existants sur 12 réussis')
    expect(root.querySelector('header .alert')).toBeNull()
  },

  'RENDERING-55': () => {
    const alert = after({ ...all, passed: 10, untested: named(2) }).querySelector('header [data-untested]')!

    expect(alert.classList).toContain('alert')
    expect(alert.textContent).toContain('CHAUFFE-1 Cas 1')
    expect(alert.textContent).toContain('CHAUFFE-2 Cas 2')
  },

  'RENDERING-56': () => {
    const alert = after({ ...all, test_changed: changed(false) }).querySelector('header [data-test-changed]')!

    expect(alert.textContent).toMatch(/CHAUFFE-1 Cas 1 : test modifié, à justifier/)
  },
})

test('un comportement qui ne réussit plus se voit dans la couleur du résumé', () => {
  expect(shown(after(all))!.classList).not.toContain('missing')
  expect(shown(after({ ...all, passed: 11 }))!.classList).toContain('missing')
})

test('les nombres s’accordent', () => {
  expect(shown(after({ ...all, total: 2, passed: 1 }))!.textContent).toContain('1 comportement existant sur 2 réussi')
  expect(shown(after({ ...all, total: 0, passed: 0 }))!.textContent).toBe(
    "Non-régression : aucun scénario n'existait avant",
  )
})

test('un changement partagé par plusieurs tests est précisé', () => {
  const alert = after({ ...all, test_changed: changed(true) }).querySelector('[data-test-changed]')!
  expect(alert.textContent).toContain('test modifié (partie commune du fichier), à justifier')
})

test('une longue liste est repliée, mais reste complète', () => {
  const untested = (count: number) =>
    after({ ...all, total: 20, passed: 0, untested: named(count) }).querySelector('[data-untested] details')!
  expect(untested(5).hasAttribute('open')).toBe(true)
  expect(untested(6).hasAttribute('open')).toBe(false)
  expect(untested(6).querySelectorAll('li')).toHaveLength(6)
})

test('sans résultat de test, la page ne dit rien de la non-régression', () => {
  expect(shown(after())).toBeNull()
  expect(shown(open(page([heating])))).toBeNull()
})
