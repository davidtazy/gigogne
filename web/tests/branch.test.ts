/** Scénarios d'acceptation du nom de la branche (`features/branche.feature`). */
import { expect } from 'vitest'
import feature from '../features/branche.feature?raw'
import type { PageData } from '../src/page-data'
import { checkScenarios, open, page } from './support'

const header = (names: Partial<PageData>) =>
  open({ ...page([]), ...names }).querySelector('header')!.textContent

checkScenarios(feature, {
  'RENDERING-50': () => {
    const branch = 'docs/texte-dernier-plein'
    expect(header({ before: 'main', after: branch, branch })).toContain(
      'Branche docs/texte-dernier-plein, comparée à main',
    )
  },

  // Le remplacement de « HEAD » est vérifié dans `tests/cli.rs`, avec un vrai dépôt.
  'RENDERING-51': () => {
    expect(header({ before: 'main', after: 'cae12a1' })).toContain('Commit cae12a1, comparé à main')
  },
})
