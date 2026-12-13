/** Scénarios d'acceptation des chemins changés dans la carte (`features/chemins.feature`). */
import { expect, test } from 'vitest'
import feature from '../features/chemins.feature?raw'
import type { PageComponent } from '../src/page-data'
import { box, checkScenarios, component, domain, open, page } from './support'

const withPaths = (name: string, added: string[], removed: string[], modified: string[] = []): PageComponent => ({
  ...component(name, 'modified', { modified }),
  paths: { added, removed },
})
const show = (changed: PageComponent) =>
  open(page([domain('Domaine', 'modified', [changed, component('Noyau', 'unchanged')])]))

/** Chemins visibles dans une boîte, avec leur statut. */
const paths = (root: HTMLElement, name: string) =>
  [...box(root, name).querySelectorAll('[data-paths] li')].map(
    (line) => `${line.querySelector('.path')!.textContent} ${line.className}`,
  )

checkScenarios(feature, {
  'RENDERING-42': () => {
    const root = show(withPaths('Projet', ['README.md'], ['.']))

    expect(paths(root, 'Projet')).toEqual(['. deleted', 'README.md added'])
    // Le signe et le mot doublent la couleur.
    expect(box(root, 'Projet').textContent).toMatch(/retiré.*ajouté/)
  },

  'RENDERING-43': () => {
    const root = show(withPaths('Envoi', ['src/fax'], []))

    expect(box(root, 'Envoi').dataset.status).toBe('modified')
    expect(box(root, 'Envoi').textContent).toContain('frontière changée')
    // Aucun fichier changé à montrer : rien à ouvrir.
    expect(box(root, 'Envoi').querySelector('button')).toBeNull()
  },
})

test('les fichiers changés restent à part, derrière un clic', () => {
  const root = show(withPaths('Projet', ['README.md'], [], ['Cargo.toml']))

  expect(box(root, 'Projet').textContent).toContain('1 fichier changé, frontière changée')
  expect(box(root, 'Projet').textContent).not.toContain('Cargo.toml')
})

test('un composant dont la carte ne change pas ne parle pas de chemins', () => {
  const root = show(withPaths('Projet', ['README.md'], []))
  expect(box(root, 'Noyau').querySelector('[data-paths]')).toBeNull()
})
