/** Les données de la page. Format décrit par `schemas/page.schema.json`. */
export interface PageData {
  version: number
  before: string
  after: string
  domains: PageDomain[]
  unmapped: PageFiles
}

export interface PageDomain {
  id: string
  name: string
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
