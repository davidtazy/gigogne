/** Scénarios d'acceptation du schéma des domaines (`features/domaines.feature`). */
import { expect, test } from 'vitest'
import { nextTick } from 'vue'
import feature from '../features/domaines.feature?raw'
import { layoutDomains, type Rect } from '../src/domain-layout'
import type { PageData, PageFlow, Status } from '../src/page-data'
import { checkScenarios, component, domain, open, page } from './support'

/** Un domaine de deux composants, pour que le zoom ait quelque chose à montrer. */
function described(name: string, responsibility?: string, first = `${name} A`, status: Status = 'unchanged') {
  const components = [component(first, status), component(`${name} B`, 'unchanged')]
  return { ...domain(name, status, components), responsibility }
}

const invoices = described('Facturation', 'Établir les factures', 'Facture')
const orders = described('Commande')
const paid: PageFlow = { from: 'Commande', to: 'Facturation', data: 'commandes payées' }
const shop = (flows: PageFlow[] = []): PageData => ({ ...page([invoices, orders]), flows })

const inDiagram = (root: HTMLElement, name: string) =>
  root.querySelector<HTMLElement>(`[data-diagram] [data-domain="${name}"]`)

checkScenarios(feature, {
  'RENDERING-30': () => {
    const root = open(shop())

    expect(inDiagram(root, 'Facturation')?.textContent).toContain('Établir les factures')
    expect(inDiagram(root, 'Commande')?.textContent).toContain('non décrit')
  },

  'RENDERING-31': () => {
    const root = open(shop([paid]))

    const arrow = root.querySelector('[data-diagram] [data-flow]')
    expect(arrow?.textContent).toBe('Commande envoie à Facturation : commandes payées')
    expect(root.querySelectorAll('[data-diagram] svg .head')).toHaveLength(1)
  },

  'RENDERING-32': async () => {
    const root = open(shop())
    expect(root.querySelector('[data-box="Facture"]')).toBeNull()

    inDiagram(root, 'Facturation')!.click()
    await nextTick()

    expect(root.querySelector('[data-box="Facture"]')).not.toBeNull()
  },

  'RENDERING-33': () => {
    const root = open(page([invoices]))

    expect(root.querySelector('[data-diagram]')).toBeNull()
  },
})

test('le schéma rouvre un domaine que le lecteur a refermé', async () => {
  const changed = described('Facturation', 'Établir les factures', 'Facture', 'modified')
  const root = open(page([changed, orders]))
  root.querySelector<HTMLElement>('[data-box="Facturation"] button')!.click()
  await nextTick()
  expect(root.querySelector('[data-box="Facture"]')).toBeNull()

  inDiagram(root, 'Facturation')!.click()
  await nextTick()

  expect(root.querySelector('[data-box="Facture"]')).not.toBeNull()
})

test('une carte sans responsabilité ni flux ne donne pas de schéma', () => {
  const root = open(page([described('A'), described('B')]))
  expect(root.querySelector('[data-diagram]')).toBeNull()
})

test('le schéma dit que ses informations ne sont pas vérifiées', () => {
  const root = open(shop([paid]))
  expect(root.querySelector('[data-diagram]')?.textContent).toContain('pas vérifié')
})

const flow = (from: string, to: string): PageFlow => ({ from, to, data: `${from} vers ${to}` })
const layout = (names: string, ...flows: string[]) =>
  layoutDomains(
    [...names].map((name) => described(name, 'Une responsabilité assez longue pour deux lignes')),
    flows.map((pair) => flow(pair[0]!, pair[1]!)),
  )
const overlap = (a: Rect, b: Rect) =>
  a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height

test.each([
  ['Gigogne', 'CEFRS', ['EC', 'EF', 'ER', 'CR', 'FR']],
  ['un cycle', 'ABC', ['AB', 'BC', 'CA']],
  ['un aller-retour', 'AB', ['AB', 'BA']],
  ['une étoile', 'ABCDEFG', ['AB', 'AC', 'AD', 'AE', 'AF', 'AG']],
  ['aucun flux', 'ABCDEFG', []],
])('rien ne se recouvre : %s', (_name, names, flows) => {
  const { boxes, arrows, width, height } = layout(names, ...flows)

  expect(boxes).toHaveLength(names.length)
  expect(arrows).toHaveLength(flows.length)
  const all: Rect[] = [...boxes, ...arrows.map((arrow) => arrow.label)]
  for (const [i, a] of all.entries()) {
    expect(a.x >= 0 && a.y >= 0 && a.x + a.width <= width && a.y + a.height <= height).toBe(true)
    for (const b of all.slice(i + 1)) expect(overlap(a, b)).toBe(false)
  }
})

test('les données descendent, et seul un retour remonte', () => {
  const { boxes, arrows } = layout('ABC', 'AB', 'BC', 'CA')
  const y = Object.fromEntries(boxes.map((box) => [box.domain.name, box.y]))

  expect(y['A']! < y['B']! && y['B']! < y['C']!).toBe(true)
  expect(arrows.map((arrow) => arrow.upward)).toEqual([false, false, true])
})

test('un flux qui saute un niveau contourne les boîtes', () => {
  const { boxes, arrows } = layout('ABC', 'AB', 'BC', 'AC')
  const middle = boxes.find((box) => box.domain.name === 'B')!
  const { label } = arrows[2]!

  const center = label.x + label.width / 2
  expect(center < middle.x || center > middle.x + middle.width).toBe(true)
})

test('le trait arrive droit dans la pointe, dans les deux sens', () => {
  const { arrows } = layout('ABC', 'AB', 'BC', 'CA')
  for (const { path, head, upward } of arrows) {
    const [, x, tip] = head.match(/^M(\S+) (\S+?)l/)!.map(Number)
    // Le bout droit : du côté de la pointe, le tracé finit ou commence par une verticale.
    const [, curveX, curveY, end] = upward
      ? path.match(/^M(\S+) (\S+?)V([\d.]+)/)!.map(Number)
      : path.match(/(\S+) (\S+?)V([\d.]+)$/)!.map(Number)

    expect(curveX).toBe(x)
    expect(Math.abs(end! - curveY!)).toBeGreaterThanOrEqual(8)
    expect(Math.min(Math.abs(tip! - end!), Math.abs(tip! - curveY!))).toBe(8)
  }
})

test('un nom trop long pour tenir à côté du statut agrandit sa boîte', () => {
  const height = (name: string) => layoutDomains([described(name, 'Aider')], []).boxes[0]!.height

  expect(height('Accompagnement')).toBeGreaterThan(height('Restitution'))
  expect(height("Suivi détaillé de l'utilisateur")).toBeGreaterThan(height('Accompagnement'))
})
