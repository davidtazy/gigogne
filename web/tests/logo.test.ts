import { expect, test } from 'vitest'
import { component, domain, open, page } from './support'

test('la page porte le logo de Gigogne', () => {
  const root = open(page([domain('script', 'modified', [component('script', 'modified')])]))
  const image = root.querySelector('header img')
  expect(image?.getAttribute('alt')).toBe('Gigogne')
  // Écrit dans la page : elle ne dépend d'aucun autre fichier.
  expect(image?.getAttribute('src')).toMatch(/^data:image\/png;base64,/)
})
