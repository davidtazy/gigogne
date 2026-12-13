/** Scénarios d'acceptation de la page montrée avant le code (`features/intention.feature`). */
import { expect, test } from 'vitest'
import feature from '../features/intention.feature?raw'
import type { PageData, PageDomain, PagePlan } from '../src/page-data'
import { box, checkScenarios, component, domain, open, page } from './support'

const plan = (domains: number, components: number, goals = ['Essayer']): PagePlan => ({
  goals,
  budget: {
    domains: { used: domains, limit: 1 },
    components: { used: components, limit: 3 },
    scenarios: { used: 1, limit: 5 },
  },
})
const before = (domains: PageDomain[], planned: PagePlan): PageData => ({ ...page(domains), plan: planned })
const tracking = domain('Suivi', 'planned', [
  component('Page web', 'planned'),
  component('Historique', 'unchanged'),
])
const header = (root: HTMLElement) => root.querySelector('header')!.textContent!

/** Les parts du budget mental, avec une alerte si elles le dépassent. */
const budget = (root: HTMLElement) =>
  [...root.querySelectorAll<HTMLElement>('[data-budget] li')].map(
    (item) => item.textContent!.trim() + (item.classList.contains('over') ? ' !' : ''),
  )

checkScenarios(feature, {
  'RENDERING-44': () => {
    const root = open(before([tracking], plan(1, 1, ['Corriger la demande manuelle'])))

    expect(root.querySelector('h1')!.textContent).toBe('Ce qui est prévu')
    expect(header(root)).toContain('Corriger la demande manuelle')
    expect(box(root, 'Page web').dataset.status).toBe('planned')
    expect(box(root, 'Page web').textContent).toContain('prévu')
    expect(box(root, 'Historique').textContent).toContain('inchangé')
  },

  'RENDERING-47': () => {
    const created = { ...component('Courriel', 'planned_new'), file_count: 0 }
    const root = open(before([domain('Suivi', 'planned', [created, component('Page web', 'unchanged')])], plan(1, 1)))

    expect(box(root, 'Courriel').textContent).toMatch(/à créer.*nouveau/)
  },

  'RENDERING-45': () => {
    const root = open(before([tracking], plan(2, 5)))

    expect(budget(root)).toEqual([
      '2 domaines sur 1, dépassé !',
      '5 composants sur 3, dépassé !',
      '1 scénario sur 5',
    ])
  },

  'RENDERING-46': () => {
    const root = open(before([tracking], plan(1, 2)))

    expect(budget(root)).toEqual(['1 domaine sur 1', '2 composants sur 3', '1 scénario sur 5'])
  },
})

test('avant le code, la page ne parle ni de changement ni de tests', () => {
  const scenario = { id: 'A-1', title: 'T', status: 'added' as const, lines: [] }
  const scenarios = { features: [{ name: 'F', scenarios: [scenario] }], unreadable: [] }
  // Écrire l'intention change Projet : ce n'est pas un composant prévu.
  const shared = domain('Socle', 'modified', [component('Projet', 'modified')])
  const root = open({ ...before([tracking, shared], plan(1, 1)), scenarios })

  expect(header(root)).not.toMatch(/changé|changement|Tests/)
  expect(header(root)).toContain('1 composant prévu sur 3')
  expect(header(root)).toContain('Scénarios : 1 ajouté')
})

test('après le code, la page ne montre pas de budget mental', () => {
  expect(open(page([tracking])).querySelector('[data-budget]')).toBeNull()
})
