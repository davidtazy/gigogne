/** Scénarios d'acceptation du diff d'un fichier (`features/diff.feature`). */
import { nextTick } from 'vue'
import { expect, test } from 'vitest'
import feature from '../features/diff.feature?raw'
import type { FileDiff, PageFiles } from '../src/page-data'
import { checkScenarios, component, domain, open, page } from './support'

/** La page, avec un composant ouvert qui contient ces fichiers. */
async function openWith(changes: Partial<PageFiles>, diffs?: Record<string, FileDiff>) {
  const invoicing = domain('Facturation', 'modified', [component('Facture', 'modified', changes)])
  const other = domain('Courrier', 'unchanged', [component('Envoi', 'unchanged')])
  const root = open({ ...page([invoicing, other]), diffs })
  root.querySelector<HTMLElement>('[data-box="Facture"] button')!.click()
  await nextTick()
  return root
}
const row = (root: HTMLElement, file: string) =>
  root.querySelector<HTMLElement>(`[data-file="${file}"]`)!
async function click(root: HTMLElement, file: string) {
  row(root, file).querySelector('button')!.click()
  await nextTick()
}
/** Les lignes montrées : ancien numéro, nouveau numéro, signe et texte. */
const lines = (root: HTMLElement, file: string) =>
  [...row(root, file).querySelectorAll('[data-diff] tr')].map((line) =>
    [...line.querySelectorAll('td')].map((cell) => cell.textContent).join('|'),
  )
const diff = (changes: Partial<FileDiff>): FileDiff => ({ added: 0, removed: 0, hunks: [], ...changes })
const replaced = diff({
  added: 1,
  removed: 1,
  hunks: [{ old: 12, new: 12, lines: [' fn total() {', '-    1', '+    2', ' }'] }],
})

checkScenarios(feature, {
  'RENDERING-62': async () => {
    const root = await openWith({ modified: ['total.rs'] }, { 'total.rs': replaced })
    expect(root.querySelector('[data-diff]')).toBeNull()

    await click(root, 'total.rs')
    expect(lines(root, 'total.rs')).toEqual([
      '12|12||fn total() {',
      '13||−|    1',
      '|13|+|    2',
      '14|14||}',
    ])

    await click(root, 'total.rs')
    expect(root.querySelector('[data-diff]')).toBeNull()
  },

  'RENDERING-63': async () => {
    const root = await openWith(
      { added: ['taxe.rs'], deleted: ['ancien.rs'] },
      {
        'taxe.rs': diff({ added: 2, hunks: [{ old: 1, new: 1, lines: ['+a', '+b'] }] }),
        'ancien.rs': diff({ removed: 1, hunks: [{ old: 1, new: 1, lines: ['-c'] }] }),
      },
    )
    await click(root, 'taxe.rs')
    await click(root, 'ancien.rs')

    expect(lines(root, 'taxe.rs')).toEqual(['|1|+|a', '|2|+|b'])
    expect(lines(root, 'ancien.rs')).toEqual(['1||−|c'])
  },

  'RENDERING-64': async () => {
    const names = ['facture.py#total', 'facture.py#envoyer']
    const root = await openWith(
      { modified: names },
      {
        'facture.py#total': diff({ added: 1, hunks: [{ old: 1, new: 1, lines: ['+total'] }] }),
        'facture.py#envoyer': diff({ added: 1, hunks: [{ old: 9, new: 10, lines: ['+envoi'] }] }),
      },
    )
    await click(root, 'facture.py#total')

    expect(lines(root, 'facture.py#total')).toEqual(['|1|+|total'])
    expect(root.textContent).not.toContain('envoi|')
    expect(row(root, 'facture.py#envoyer').querySelector('[data-diff]')).toBeNull()
  },

  'RENDERING-65': async () => {
    const shown = Array.from({ length: 500 }, (_, i) => `+ligne ${i}`)
    const long = diff({ added: 620, hunks: [{ old: 1, new: 1, lines: shown }], hidden: 120 })
    const root = await openWith({ added: ['long.rs'] }, { 'long.rs': long })
    await click(root, 'long.rs')

    expect(lines(root, 'long.rs')).toHaveLength(500)
    expect(row(root, 'long.rs').textContent).toContain('120 lignes cachées')
  },

  'RENDERING-66': async () => {
    const image = diff({ unreadable: true })
    const root = await openWith({ modified: ['logo.png'] }, { 'logo.png': image })
    await click(root, 'logo.png')

    expect(row(root, 'logo.png').textContent).toContain("n'est pas du texte : son contenu ne peut pas être affiché")
    expect(row(root, 'logo.png').textContent).not.toContain('+')
  },

  'RENDERING-67': async () => {
    const root = await openWith({ modified: ['total.rs'] }, { 'total.rs': { ...replaced, added: 2 } })

    expect(row(root, 'total.rs').querySelector('[data-counts]')!.textContent).toBe('+2 −1')
    expect(root.querySelector('[data-diff]')).toBeNull()
  },
})

test('un fichier sans aucune ligne à montrer dit pourquoi', async () => {
  const diffs = { 'vide.rs': diff({}), 'fins.rs': diff({}) }
  const root = await openWith({ added: ['vide.rs'], modified: ['fins.rs'] }, diffs)
  await click(root, 'vide.rs')
  await click(root, 'fins.rs')

  expect(row(root, 'vide.rs').textContent).toContain('Ce fichier est vide.')
  expect(row(root, 'fins.rs').textContent).toContain('Seules les fins de ligne ont changé.')
})

test('sans numéro connu, les lignes se lisent quand même', async () => {
  const method = diff({ added: 1, hunks: [{ lines: [' class A', '+x'] }] })
  const root = await openWith({ modified: ['a.py#A'] }, { 'a.py#A': method })
  await click(root, 'a.py#A')

  expect(lines(root, 'a.py#A')).toEqual(['|||class A', '||+|x'])
})

test('des données plus anciennes gardent une simple liste', async () => {
  const root = await openWith({ modified: ['total.rs'] })
  expect(row(root, 'total.rs').querySelector('button')).toBeNull()
  expect(row(root, 'total.rs').textContent).toContain('modifié')
})
