/** Outils communs aux scénarios d'acceptation de la page. */
import { afterEach, expect, test } from 'vitest'
import { createApp, type App as VueApp } from 'vue'
import App from '../src/App.vue'
import type { PageComponent, PageData, PageDomain, PageFiles, Status } from '../src/page-data'

export const files = (changes: Partial<PageFiles> = {}): PageFiles => ({
  added: [],
  modified: [],
  deleted: [],
  ...changes,
})

export const component = (name: string, status: Status, changes?: Partial<PageFiles>): PageComponent => ({
  id: name,
  name,
  status,
  file_count: 1,
  files: files(changes),
})

export const domain = (name: string, status: Status, components: PageComponent[]): PageDomain => ({
  id: name,
  name,
  status,
  components,
})

export const page = (domains: PageDomain[], unmapped?: Partial<PageFiles>): PageData => ({
  version: 1,
  before: 'v1',
  after: 'v2',
  domains,
  unmapped: files(unmapped),
})

let app: VueApp | undefined
afterEach(() => app?.unmount())

export function open(data: PageData) {
  const root = document.createElement('div')
  app = createApp(App, { data })
  app.mount(root)
  return root
}

/** La boîte qui porte ce nom. */
export function box(root: HTMLElement, name: string): HTMLElement {
  const boxes = [...root.querySelectorAll<HTMLElement>('[data-box]')]
  const found = boxes.find((b) => b.dataset.box === name)
  expect(found, `boîte « ${name} » absente de : ${root.textContent}`).toBeDefined()
  return found!
}

/** Un test par scénario écrit dans le fichier `feature`. */
export function checkScenarios(
  feature: string,
  scenarios: Record<string, () => void | Promise<void>>,
) {
  const written = [...feature.matchAll(/@(\S+)\s+Scénario: (.+)/g)]

  test('chaque scénario écrit a son test, et inversement', () => {
    expect(written.map(([, id]) => id)).toEqual(Object.keys(scenarios))
  })

  for (const [, id, title] of written) {
    test(`${id} · ${title}`, () => scenarios[id!]?.())
  }
}
