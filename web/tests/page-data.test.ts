import Ajv from 'ajv/dist/2020'
import { expect, test } from 'vitest'
import schema from '../../schemas/page.schema.json'
import example from '../example.json'
import { changedFiles, count, scenarioSummary, type PageScenario } from '../src/page-data'

test("l'exemple respecte le schéma publié", () => {
  const validate = new Ajv().compile(schema)
  validate(example)
  expect(validate.errors).toBeNull()
})

test('les fichiers changés sont triés par chemin, tous statuts confondus', () => {
  const files = { added: ['c', 'a'], modified: ['b'], deleted: ['d'] }
  expect(changedFiles(files).map((f) => `${f.path} ${f.status}`)).toEqual([
    'a added',
    'b modified',
    'c added',
    'd deleted',
  ])
})

test('le nom compté prend un s au pluriel seulement', () => {
  expect([0, 1, 2].map((n) => count(n, 'fichier'))).toEqual(['0 fichier', '1 fichier', '2 fichiers'])
})

test('le résumé commence par les scénarios que le développeur avait validés', () => {
  const scenario = (status: PageScenario['status']) => ({ id: null, title: '', status, lines: [] })
  const features = [
    { name: 'A', scenarios: [scenario('added'), scenario('modified')] },
    { name: 'B', scenarios: [scenario('added'), scenario('deleted')] },
  ]
  const unreadable = [{ file: 'a.feature', reason: '' }]

  expect(scenarioSummary({ features, unreadable })).toBe(
    '1 modifié, 1 supprimé, 2 ajoutés, 1 fichier illisible',
  )
  expect(scenarioSummary({ features: [], unreadable: [] })).toBe('')
})
