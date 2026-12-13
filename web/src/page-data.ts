import type { InjectionKey } from 'vue'

/** Les données de la page. Format décrit par `schemas/page.schema.json`. */
export interface PageData {
  version: number
  before: string
  after: string
  /** La branche montrée. Absente pour un simple commit. */
  branch?: string
  domains: PageDomain[]
  /** Déclarés dans la carte, pas vérifiés dans le code. */
  flows?: PageFlow[]
  /** Ce que l'agent compte faire. Présent seulement avant le code. */
  plan?: PagePlan
  /** Ce que l'agent dit avoir fait. Absent avant le code et des données plus anciennes. */
  summary?: PageSummary
  /** Ce qui diffère de l'intention. Absent avant le code. */
  gaps?: PageGaps
  /** Commit dont la carte est illisible : les flux n'ont pas pu être comparés. */
  unreadable_map?: string
  unmapped: PageFiles
  /** Les lignes changées, par nom de fichier ou de fonction. Absent avant le code et des données plus anciennes. */
  diffs?: Record<string, FileDiff>
  scenarios?: PageScenarios
  /** Aucun scénario n'est relié à un composant : on ne sait pas ce qui est protégé. */
  unlinked?: boolean
  /** Absent sans rapport de tests. */
  results?: PageResults
}

export interface FileDiff {
  /** Nombre de lignes ajoutées et retirées, même si le diff est coupé. */
  added: number
  removed: number
  hunks: Hunk[]
  /** Lignes que la page n'a pas reçues, parce que le diff est trop long. */
  hidden?: number
  /** Le contenu n'est pas du texte. */
  unreadable?: boolean
}

/** Des lignes qui se suivent. */
export interface Hunk {
  /** Numéros de la première ligne, avant et après, s'ils sont connus. */
  old?: number
  new?: number
  /** Chaque ligne commence par `+`, `-` ou une espace. */
  lines: string[]
}

/** Donne les diffs aux listes de fichiers, sans passer par chaque boîte. */
export const diffsKey: InjectionKey<Record<string, FileDiff>> = Symbol('diffs')

/** Écrit par l'agent : une affirmation, que rien ne vérifie. */
export interface PageSummary {
  goals: string[]
  done: string[]
  not_done: string[]
  /** Les fichiers qui n'ont pas pu être lus, et pourquoi. */
  unreadable?: string
}

export interface PageGaps {
  /** Pourquoi les écarts ne sont pas connus. */
  unknown?: string
  found: { kind: GapKind; name: string }[]
}

export type GapKind =
  | 'unannounced_component'
  | 'unchanged_component'
  | 'unannounced_scenario'
  | 'missing_scenario'

export interface PagePlan {
  goals: string[]
  /** Les travaux prévus. Absent si l'agent ne les décrit pas. */
  work?: string[]
  /** Ce que l'évolution annonce, et la limite pour rester compréhensible. */
  budget: Record<'domains' | 'components' | 'scenarios', { used: number; limit: number }>
}

export interface PageResults {
  /** Scénarios en échec que l'évolution n'a pas changés. */
  regressions: { id: string | null; title: string; feature: string; lines: string[] }[]
  /** Rapports plus anciens que le code, avec le fichier changé depuis. */
  outdated: { report: string; file: string }[]
  /** Absent des données plus anciennes. */
  existing?: PageExisting
}

/** Les comportements existants : les scénarios que l'évolution n'a pas changés. */
export interface PageExisting {
  total: number
  passed: number
  /** Ceux qu'aucun test n'a vérifiés. */
  untested: ExistingScenario[]
  /** Ceux dont l'évolution a modifié un test. */
  test_changed: (ExistingScenario & {
    /** Le test lui-même n'a pas changé, seulement le reste de son fichier. */
    shared: boolean
  })[]
}

export interface ExistingScenario {
  id: string | null
  title: string
}

export type Outcome = 'passed' | 'failed' | 'untested' | 'outdated'

export interface PageScenarios {
  features: { name: string; scenarios: PageScenario[] }[]
  unreadable: { file: string; reason: string }[]
}

export interface PageScenario {
  id: string | null
  title: string
  status: 'added' | 'modified' | 'deleted'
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
  /** Absent : on ne sait pas s'il a changé. */
  status?: Status
  /** Données envoyées avant, si elles ont changé. */
  former?: string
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
  /** Chemins que la carte ajoute ou retire. Absent si elle n'a pas changé pour ce composant. */
  paths?: { added: string[]; removed: string[] }
  /** Scénarios reliés, si son code a changé. Le lien est déclaré, pas mesuré. */
  protection?: LinkedScenario[]
}

export interface LinkedScenario extends ExistingScenario {
  /** `unchanged` : il existait avant. */
  status: 'added' | 'modified' | 'unchanged'
  /** Absent sans rapport de tests. */
  outcome?: Outcome
}

/** « 4 existants réussis, 5 nouveaux réussis ». */
export function protectionSummary(scenarios: LinkedScenario[]): string {
  const words = { unchanged: ['existant', 'existants'], modified: ['modifié', 'modifiés'], added: ['nouveau', 'nouveaux'] }
  return (['unchanged', 'modified', 'added'] as const)
    .map((status) => {
      const group = scenarios.filter((scenario) => scenario.status === status)
      const passed = group.filter((scenario) => scenario.outcome === 'passed').length
      const tested = group.some((scenario) => scenario.outcome)
      const shown = tested ? passed : group.length
      const text = `${shown} ${words[status][shown > 1 ? 1 : 0]}`
      if (!group.length || !tested) return group.length ? text : ''
      const result = `${text} réussi${passed > 1 ? 's' : ''}`
      return passed < group.length ? `${result} sur ${group.length}` : result
    })
    .filter(Boolean)
    .join(', ')
}

export interface PageFiles {
  added: string[]
  modified: string[]
  deleted: string[]
}

/** `planned` et `planned_new` : annoncé, avant le code ; `planned_new` n'a encore aucun fichier. */
export type Status = 'added' | 'modified' | 'deleted' | 'unchanged' | 'planned' | 'planned_new'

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

/** « 1 modifié, 2 ajoutés » : d'abord ce qui existait déjà. Vide si rien n'a changé. */
export function statusSummary(statuses: (Status | undefined)[]): string {
  const words = { modified: 'modifié', deleted: 'supprimé', added: 'ajouté' }
  return (['modified', 'deleted', 'added'] as const)
    .map((status) => ({ quantity: statuses.filter((s) => s === status).length, word: words[status] }))
    .filter(({ quantity }) => quantity > 0)
    .map(({ quantity, word }) => count(quantity, word))
    .join(', ')
}

/** Les scénarios changés, puis les fichiers illisibles. Vide s'il n'y a rien. */
export function scenarioSummary({ features, unreadable }: PageScenarios): string {
  const statuses = features.flatMap((feature) => feature.scenarios.map((scenario) => scenario.status))
  const files = `${count(unreadable.length, 'fichier')} ${unreadable.length > 1 ? 'illisibles' : 'illisible'}`
  return [statusSummary(statuses), unreadable.length && files].filter(Boolean).join(', ')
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

/** Vrai si l'on sait que ce flux a changé. */
export function isChanged({ status }: PageFlow): boolean {
  return status !== undefined && status !== 'unchanged'
}
