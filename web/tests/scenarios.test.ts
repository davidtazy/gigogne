/** Scénarios d'acceptation de la page (`features/page.feature`). */
import { afterEach, expect, test } from 'vitest'
import { createApp, nextTick, type App as VueApp } from 'vue'
import feature from '../features/page.feature?raw'
import App from '../src/App.vue'
import type { PageComponent, PageData, PageDomain, PageFiles, Status } from '../src/page-data'

const files = (changes: Partial<PageFiles> = {}): PageFiles => ({
  added: [],
  modified: [],
  deleted: [],
  ...changes,
})

const component = (name: string, status: Status, changes?: Partial<PageFiles>): PageComponent => ({
  id: name,
  name,
  status,
  file_count: 1,
  files: files(changes),
})

const domain = (name: string, status: Status, components: PageComponent[]): PageDomain => ({
  id: name,
  name,
  status,
  components,
})

const page = (domains: PageDomain[], unmapped?: Partial<PageFiles>): PageData => ({
  version: 1,
  before: 'v1',
  after: 'v2',
  domains,
  unmapped: files(unmapped),
})

let app: VueApp | undefined
afterEach(() => app?.unmount())

function open(data: PageData) {
  const root = document.createElement('div')
  app = createApp(App, { data })
  app.mount(root)
  return root
}

/** La boîte qui porte ce nom. */
function box(root: HTMLElement, name: string): HTMLElement {
  const boxes = [...root.querySelectorAll<HTMLElement>('[data-box]')]
  const found = boxes.find((b) => b.dataset.box === name)
  expect(found, `boîte « ${name} » absente de : ${root.textContent}`).toBeDefined()
  return found!
}

const modifiedInvoice = component('Facture', 'modified', { modified: ['src/billing/total.rs'] })

const scenarios: Record<string, () => void | Promise<void>> = {
  'RENDERING-4': () => {
    const core = component('Noyau', 'unchanged')
    const root = open(page([domain('Facturation', 'modified', [modifiedInvoice, core])]))

    expect(box(root, 'Facture').dataset.status).toBe('modified')
    expect(box(root, 'Facture').textContent).toContain('modifié')
    expect(box(root, 'Noyau').dataset.status).toBe('unchanged')
    expect(box(root, 'Noyau').textContent).not.toContain('modifié')
  },

  'RENDERING-5': async () => {
    const root = open(page([domain('Facturation', 'modified', [modifiedInvoice])]))
    expect(root.textContent).not.toContain('total.rs')

    box(root, 'Facture').querySelector('button')!.click()
    await nextTick()

    const file = box(root, 'Facture').querySelector('li')!
    expect(file.textContent).toContain('total.rs')
    expect(file.textContent).toContain('modifié')
  },

  'RENDERING-6': () => {
    const mail = domain('Courrier', 'unchanged', [component('Envoi', 'unchanged')])
    const root = open(page([mail]))

    expect(box(root, 'Courrier').textContent).toContain('Courrier')
    expect(root.textContent).not.toContain('Envoi')
  },

  'RENDERING-7': () => {
    const script = component('sauvegarde', 'modified', { modified: ['backup.sh'] })
    const root = open(page([domain('sauvegarde', 'modified', [script])]))

    expect(root.querySelectorAll('[data-box]')).toHaveLength(1)
    expect(box(root, 'sauvegarde').dataset.status).toBe('modified')
  },

  'RENDERING-8': () => {
    const root = open(page([], { deleted: ['notes.txt'] }))

    const unmapped = root.querySelector('[data-unmapped]')
    expect(unmapped?.textContent).toContain('notes.txt')
    expect(unmapped?.textContent).toContain('supprimé')
  },
}

const written = [...feature.matchAll(/@(\S+)\s+Scénario: (.+)/g)]

test('chaque scénario écrit a son test, et inversement', () => {
  expect(written.map(([, id]) => id)).toEqual(Object.keys(scenarios))
})

for (const [, id, title] of written) {
  test(`${id} · ${title}`, () => scenarios[id!]?.())
}
