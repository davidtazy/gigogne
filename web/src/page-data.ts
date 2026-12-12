/** Les données de la page. Format décrit par `schemas/page.schema.json`. */
export interface PageData {
  version: number
  before: string
  after: string
  domains: PageDomain[]
  /** Déclarés dans la carte, pas vérifiés dans le code. */
  flows?: PageFlow[]
  unmapped: PageFiles
  scenarios?: PageScenarios
  /** Absent sans rapport de tests. */
  results?: PageResults
}

export interface PageResults {
  /** Scénarios en échec que l'évolution n'a pas changés. */
  regressions: { id: string | null; title: string; feature: string; lines: string[] }[]
  /** Rapports plus anciens que le code, avec le fichier changé depuis. */
  outdated: { report: string; file: string }[]
}

export type Outcome = 'passed' | 'failed' | 'untested' | 'outdated'

export interface PageScenarios {
  features: { name: string; scenarios: PageScenario[] }[]
  unreadable: { file: string; reason: string }[]
}

export interface PageScenario {
  id: string | null
  title: string
  status: Exclude<Status, 'unchanged'>
  outcome?: Outcome
  /** Le scénario en entier ; l'avant et l'après s'il est modifié. */
  lines: PageLine[]
}

export interface PageLine {
  status: 'added' | 'removed' | 'unchanged'
  text: string
}

/** Des données envoyées par un domaine à un autre, désignés par leur identifiant. */
export interface PageFlow {
  from: string
  to: string
  data: string
}

export interface PageDomain {
  id: string
  name: string
  /** Ce que fait le domaine. Absent si la carte ne le dit pas. */
  responsibility?: string
  status: Status
  components: PageComponent[]
}

export interface PageComponent {
  id: string
  name: string
  status: Status
  file_count: number
  files: PageFiles
}

export interface PageFiles {
  added: string[]
  modified: string[]
  deleted: string[]
}

export type Status = 'added' | 'modified' | 'deleted' | 'unchanged'

export interface ChangedFile {
  path: string
  status: Status
}

/** Les fichiers changés, triés par chemin. */
export function changedFiles(files: PageFiles): ChangedFile[] {
  const listed = (paths: string[], status: Status) => paths.map((path) => ({ path, status }))
  return [
    ...listed(files.added, 'added'),
    ...listed(files.modified, 'modified'),
    ...listed(files.deleted, 'deleted'),
  ].sort((a, b) => (a.path < b.path ? -1 : 1))
}

/** « 3 fichiers », « 1 composant » : le nom prend un s au pluriel. */
export function count(quantity: number, noun: string): string {
  return `${quantity} ${noun}${quantity > 1 ? 's' : ''}`
}

/** « 1 modifié, 2 ajoutés » : d'abord ce que le développeur avait validé. Vide s'il n'y a rien. */
export function scenarioSummary({ features, unreadable }: PageScenarios): string {
  const scenarios = features.flatMap((feature) => feature.scenarios)
  const words = { modified: 'modifié', deleted: 'supprimé', added: 'ajouté' }
  const parts = (['modified', 'deleted', 'added'] as const)
    .map((status) => ({
      quantity: scenarios.filter((scenario) => scenario.status === status).length,
      word: words[status],
    }))
    .filter(({ quantity }) => quantity > 0)
    .map(({ quantity, word }) => count(quantity, word))
  if (unreadable.length) {
    parts.push(`${count(unreadable.length, 'fichier')} ${unreadable.length > 1 ? 'illisibles' : 'illisible'}`)
  }
  return parts.join(', ')
}

/** Ce que disent les tests, en commençant par ce qui doit alerter. */
export function testSummary({ scenarios, results }: PageData): string {
  if (!results) return ''
  const changed = scenarios?.features.flatMap((feature) => feature.scenarios) ?? []
  const having = (outcome: Outcome) => changed.filter((s) => s.outcome === outcome).length
  const outdated = having('outdated')
  const parts = [
    having('failed') && count(having('failed'), 'échoué'),
    results.regressions.length && count(results.regressions.length, 'régression'),
    outdated && `${outdated} à relancer`,
    having('untested') && count(having('untested'), 'non testé'),
    having('passed') && count(having('passed'), 'réussi'),
  ].filter(Boolean)
  if (parts.length) return parts.join(', ')
  return results.outdated.length ? 'à relancer' : 'aucun scénario en échec'
}
