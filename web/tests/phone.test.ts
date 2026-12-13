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
    shown: () => full * Number(/scale\((.+)\)/.exec(canvas.style.transform)![1]),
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

test('les cadres suivent la taille des textes choisie sur le téléphone', async () => {
  // Les textes agrandis demandent plus de hauteur que le schéma n'en prévoit.
  const needed = 260
  vi.spyOn(HTMLElement.prototype, 'offsetHeight', 'get').mockReturnValue(needed)
  const { root } = await openOn(343)

  const items = [...root.querySelectorAll<HTMLElement>('[data-domain], [data-flow]')]
  const rects = items.map(({ style }) => {
    const [left, top, width, height] = [style.left, style.top, style.width, style.height].map(parseFloat)
    return { left: left!, top: top!, right: left! + width!, bottom: top! + height! }
  })
  expect(rects).toHaveLength(9)
  for (const [i, a] of rects.entries()) {
    expect(a.bottom - a.top).toBe(needed)
    for (const b of rects.slice(i + 1)) {
      const apart = a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top
      expect(apart, JSON.stringify([a, b])).toBe(true)
    }
  }
})
