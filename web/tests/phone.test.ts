/** Scénarios d'acceptation de la page sur un téléphone (`features/telephone.feature`). */
import { nextTick } from 'vue'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import feature from '../features/telephone.feature?raw'
import type { PageData, PageFlow } from '../src/page-data'
import { checkScenarios, component, domain, open, page } from './support'

// jsdom ne calcule aucune mise en page : on lui donne la largeur du cadre.
let screen = 0
beforeEach(() => {
  vi.stubGlobal(
    'ResizeObserver',
    class {
      constructor(private measure: () => void) {}
      observe = () => this.measure()
      disconnect = () => {}
    },
  )
  vi.spyOn(Element.prototype, 'clientWidth', 'get').mockImplementation(() => screen)
})
afterEach(() => {
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

const names = ['Commande', 'Facture', 'Stock', 'Livraison', 'Courrier']
const flow = (from: string, to: string): PageFlow => ({ from, to, data: `de ${from} à ${to}` })
const project: PageData = {
  ...page(names.map((name) => domain(name, 'unchanged', [component(`${name} 1`, 'unchanged')]))),
  flows: names.slice(1).map((name) => flow('Commande', name)),
}

async function openOn(width: number) {
  screen = width
  const root = open(project)
  await nextTick()
  const canvas = root.querySelector<HTMLElement>('.canvas')!
  const full = parseFloat(canvas.style.getPropertyValue('--width'))
  return {
    root,
    full,
    shown: () => full * Number(canvas.style.zoom),
    button: () => root.querySelector<HTMLButtonElement>('[data-enlarge]'),
  }
}

checkScenarios(feature, {
  'RENDERING-52': async () => {
    const { root, full, shown } = await openOn(343)

    expect(full).toBeGreaterThan(343)
    expect(shown()).toBeLessThanOrEqual(343)
    expect(root.querySelectorAll('[data-line]')).toHaveLength(4)
    expect(root.querySelector('.compact')).toBeNull()
  },

  'RENDERING-53': async () => {
    const { full, shown, button } = await openOn(343)

    expect(button()!.textContent).toBe('Agrandir')
    button()!.click()
    await nextTick()
    expect(shown()).toBe(full)

    expect(button()!.textContent).toBe('Voir en entier')
    button()!.click()
    await nextTick()
    expect(shown()).toBeLessThanOrEqual(343)
  },
})

test('un écran assez large ne propose pas d’agrandir', async () => {
  const { full, shown, button } = await openOn(2000)
  expect(button()).toBeNull()
  expect(shown()).toBe(full)
})
