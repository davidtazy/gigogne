/** Scénarios d'acceptation des flux changés (`features/flux.feature`). */
import { expect, test } from 'vitest'
import feature from '../features/flux.feature?raw'
import type { PageData, PageFlow, Status } from '../src/page-data'
import { checkScenarios, component, domain, open, page } from './support'

const framing = domain('Cadrage', 'unchanged', [component('Scénarios', 'unchanged')])
const comparison = domain('Comparaison', 'unchanged', [component('Constat', 'unchanged')])

const flow = (status: Status, data = 'scénarios', former?: string): PageFlow => ({
  from: 'Cadrage',
  to: 'Comparaison',
  data,
  status,
  former,
})
const withFlows = (...flows: PageFlow[]): PageData => ({ ...page([framing, comparison]), flows })
const header = (root: HTMLElement) => root.querySelector('header')!.textContent

/** Étiquette de la seule flèche, et statut de son tracé. */
function arrow(root: HTMLElement) {
  const label = root.querySelector('[data-diagram] [data-flow]')!.textContent
  return { label, line: root.querySelector('[data-diagram] svg [data-line]')!.classList }
}

checkScenarios(feature, {
  'RENDERING-34': () => {
    const root = open(withFlows(flow('added')))

    expect(arrow(root).label).toMatch(/scénarios.*ajouté/)
    expect(arrow(root).line).toContain('added')
    expect(header(root)).toContain('Flux : 1 ajouté')
  },

  'RENDERING-35': () => {
    const root = open(withFlows(flow('modified', 'intentions', 'scénarios')))

    expect(arrow(root).label).toMatch(/scénarios.*intentions.*modifié/)
    expect(arrow(root).line).toContain('modified')
    expect(root.querySelector('[data-flow] del')?.textContent).toBe('scénarios')
  },

  'RENDERING-36': () => {
    const root = open(withFlows(flow('deleted')))

    expect(arrow(root).label).toMatch(/scénarios.*supprimé/)
    expect(arrow(root).line).toContain('deleted')
  },

  'RENDERING-37': () => {
    const root = open(withFlows(flow('unchanged')))

    expect(arrow(root).label).not.toMatch(/ajouté|modifié|supprimé|inchangé/)
    expect([...arrow(root).line]).toEqual(['line', 'unchanged'])
    expect(header(root)).not.toContain('Flux')
  },
})

test('la page dit quand les flux ne peuvent pas être comparés', () => {
  const root = open({ ...withFlows(flow('unchanged')), unreadable_map: 'v1' })
  expect(header(root)).toContain('Flux : non comparés, la carte de v1 est illisible')
})
