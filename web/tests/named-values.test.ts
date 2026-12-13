/** Scénarios d'acceptation des valeurs nommées (`features/valeurs.feature`). */
import { expect, test } from 'vitest'
import feature from '../features/valeurs.feature?raw'
import type { PageData, PageLine } from '../src/page-data'
import { splitValues } from '../src/step-text'
import { box, checkScenarios, component, domain, open, page } from './support'

const heating = domain('Chauffe-eau', 'modified', [component('Règles', 'modified')])

/** La page d'une évolution qui modifie un seul scénario, « Arrêter ». */
function openLines(...lines: PageLine[]): HTMLElement {
  const scenario = { id: 'CHAUFFE-1', title: 'Arrêter', status: 'modified' as const, lines }
  const features = [{ name: 'Piloter', scenarios: [scenario] }]
  return box(open({ ...page([heating]), scenarios: { features, unreadable: [] } }), 'Arrêter')
}

/** Nom et valeur de chaque valeur nommée. */
function values(root: Element | null) {
  const found = [...(root?.querySelectorAll('[data-value]') ?? [])]
  return found.map((value) => [
    value.querySelector('[data-name]')?.textContent,
    value.querySelector('strong')?.textContent,
  ])
}

checkScenarios(feature, {
  'RENDERING-38': () => {
    const root = openLines({ status: 'unchanged', text: 'Et un [import maximal = 1000 W]' })

    expect(values(root)).toEqual([['import maximal', '1000 W']])
    expect(root.textContent).not.toMatch(/[[\]]/)
  },

  'RENDERING-39': () => {
    const root = openLines(
      { status: 'removed', text: 'Et un [import maximal = 1000 W]' },
      { status: 'added', text: 'Et un [import maximal = 1200 W]' },
    )

    expect(values(root.querySelector('del'))).toEqual([['import maximal', '1000 W']])
    expect(values(root.querySelector('ins'))).toEqual([['import maximal', '1200 W']])
  },

  'RENDERING-40': () => {
    const root = openLines({ status: 'unchanged', text: 'Et la liste [rouge, bleu]' })

    expect(root.textContent).toContain('la liste [rouge, bleu]')
    expect(values(root)).toEqual([])
  },
})

test('une régression montre aussi ses valeurs nommées', async () => {
  const regression = {
    id: 'CHAUFFE-1',
    title: 'Arrêter',
    feature: 'Piloter',
    lines: ['Quand la maison importe [import = 1001 W]'],
  }
  const data: PageData = { ...page([heating]), results: { regressions: [regression], outdated: [] } }
  const root = box(open(data), 'Arrêter')
  root.querySelector('button')!.click()
  await Promise.resolve()

  expect(values(root)).toEqual([['import', '1001 W']])
})

test('une phrase garde son texte autour de plusieurs valeurs', () => {
  expect(splitValues('[import = 299 W] et [soleil = 1001 W] pendant 1 minute')).toEqual([
    { name: 'import', value: '299 W' },
    ' et ',
    { name: 'soleil', value: '1001 W' },
    ' pendant 1 minute',
  ])
})

test("seule la notation exacte est reconnue, et rien n'est perdu", () => {
  for (const text of ['[a=b]', '[ = b]', '[a = ]', 'a = b', '[a = b', '//div[@id="x"]', '']) {
    expect(splitValues(text).join('')).toBe(text)
  }
  // La valeur peut contenir un signe égal, pas le nom.
  expect(splitValues('[formule = a = b]')).toEqual([{ name: 'formule', value: 'a = b' }])
})
