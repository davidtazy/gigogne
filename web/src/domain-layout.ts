/** Place les domaines et leurs flux : les données descendent, les boîtes ne se recouvrent pas. */
import { isChanged, type PageDomain, type PageFlow } from './page-data'

export interface Rect {
  x: number
  y: number
  width: number
  height: number
}

export interface Layout {
  width: number
  height: number
  boxes: (Rect & { domain: PageDomain })[]
  /** Un flux : son étiquette, et le tracé qui va d'un domaine à l'autre. */
  arrows: { flow: PageFlow; label: Rect; path: string; head: string; upward: boolean }[]
}

/** Ce qui occupe une place sur une ligne : un domaine, une étiquette ou le passage d'un flux. */
interface Node extends Rect {
  up: Node[]
  down: Node[]
}

/** Un flux orienté vers le bas. `upward` : les données vont en fait vers le haut. */
interface Edge {
  flow: PageFlow
  top: string
  bottom: string
  upward: boolean
}

const BOX_WIDTH = 220
const LABEL_WIDTH = 150
const COLUMN_GAP = 24
const ROW_GAP = 40
/** Hauteur de la pointe, et du bout droit qui y mène : il montre où va la flèche. */
const HEAD = 8
const STRAIGHT = 10
const ISOLATED_PER_ROW = 3

/** Nombre de lignes d'un texte, estimé large : mieux vaut un peu de vide qu'un débordement. */
const lines = (text: string, perLine: number) => Math.max(1, Math.ceil(text.length / perLine))

/** Hauteur que demande vraiment un texte, quand elle est connue : le lecteur a pu l'agrandir. */
export type Heights = Map<PageDomain | PageFlow, number>

export function layoutDomains(
  domains: PageDomain[],
  flows: PageFlow[],
  heights: Heights = new Map(),
): Layout {
  const boxHeight = (domain: PageDomain) => Math.max(boxEstimate(domain), heights.get(domain) ?? 0)
  const labelHeight = (flow: PageFlow) => Math.max(labelEstimate(flow), heights.get(flow) ?? 0)
  const edges = orient(domains, flows)
  const levels = findLevels(domains, edges)
  const rows: Node[][] = []
  const place = (row: number, width: number, height: number): Node => {
    const node: Node = { x: 0, y: 0, width, height, up: [], down: [] }
    while (rows.length <= row) rows.push([])
    rows[row]!.push(node)
    return node
  }

  // Une ligne sur deux porte les domaines, l'autre les étiquettes.
  const linked = domains.filter((domain) => levels.has(domain.id))
  const nodes = new Map(linked.map((d) => [d.id, place(levels.get(d.id)! * 2, BOX_WIDTH, boxHeight(d))]))
  const chains = edges.map((edge) => {
    const first = levels.get(edge.top)! * 2
    const last = levels.get(edge.bottom)! * 2
    // Un flux qui saute un niveau porte son étiquette à côté des boîtes qu'il contourne.
    const labelRow = last - first > 2 ? first + 2 : first + 1
    const chain = [nodes.get(edge.top)!]
    let label = chain[0]!
    for (let row = first + 1; row < last; row++) {
      const node = row === labelRow ? place(row, LABEL_WIDTH, labelHeight(edge.flow)) : place(row, 8, 0)
      if (row === labelRow) label = node
      chain.push(node)
    }
    chain.push(nodes.get(edge.bottom)!)
    for (const [i, node] of chain.slice(1).entries()) {
      chain[i]!.down.push(node)
      node.up.push(chain[i]!)
    }
    return { edge, chain, label }
  })

  const ordered = reduceCrossings(rows)
  align(ordered)

  // Les domaines sans flux viennent en dernier, sur leurs propres lignes.
  const isolated = domains.filter((domain) => !levels.has(domain.id))
  for (let i = 0; i < isolated.length; i += ISOLATED_PER_ROW) {
    const row = isolated.slice(i, i + ISOLATED_PER_ROW).map((domain) => {
      const node = { x: 0, y: 0, width: BOX_WIDTH, height: boxHeight(domain), up: [], down: [] }
      nodes.set(domain.id, node)
      return node
    })
    pack(row)
    ordered.push(row)
  }

  const { width, height } = settle(ordered)
  return {
    width,
    height,
    boxes: domains.map((domain) => ({ domain, ...rect(nodes.get(domain.id)!) })),
    arrows: chains.map(({ edge, chain, label }) => ({
      flow: edge.flow,
      label: rect(label),
      path: trace(chain, edge.upward),
      head: head(chain, edge.upward),
      upward: edge.upward,
    })),
  }
}

function boxEstimate(domain: PageDomain): number {
  // Un nom court laisse la place au statut sur sa ligne ; sinon, le statut passe en dessous.
  const title = domain.name.length <= 12 ? 1 : lines(domain.name, 20) + 1
  return 24 + 24 * title + 20 * lines(domain.responsibility ?? '', 26)
}

function labelEstimate(flow: PageFlow): number {
  const former = flow.former ? lines(flow.former, 20) : 0
  const status = isChanged(flow) ? 1 : 0
  return 4 + 18 * (former + lines(flow.data, 20) + status)
}

const rect = ({ x, y, width, height }: Rect): Rect => ({ x, y, width, height })

/** Oriente les flux vers le bas, en retournant ceux qui fermeraient une boucle. */
function orient(domains: PageDomain[], flows: PageFlow[]): Edge[] {
  const upward = new Set<PageFlow>()
  const state = new Map<string, 'open' | 'done'>()
  const visit = (id: string) => {
    state.set(id, 'open')
    for (const flow of flows.filter((f) => f.from === id)) {
      if (state.get(flow.to) === 'open') upward.add(flow)
      else if (!state.has(flow.to)) visit(flow.to)
    }
    state.set(id, 'done')
  }
  // D'abord les domaines qui ne reçoivent rien : ce sont les points de départ naturels.
  const receives = (id: string) => flows.some((flow) => flow.to === id)
  const ids = domains.map((domain) => domain.id)
  for (const id of [...ids.filter((i) => !receives(i)), ...ids]) if (!state.has(id)) visit(id)

  return flows.map((flow) => {
    const up = upward.has(flow)
    return { flow, top: up ? flow.to : flow.from, bottom: up ? flow.from : flow.to, upward: up }
  })
}

/** Niveau de chaque domaine relié : un de plus que le plus bas de ceux qui lui envoient. */
function findLevels(domains: PageDomain[], edges: Edge[]): Map<string, number> {
  const levels = new Map<string, number>()
  const level = (id: string): number => {
    const known = levels.get(id)
    if (known !== undefined) return known
    const above = edges.filter((edge) => edge.bottom === id).map((edge) => level(edge.top))
    const found = Math.max(-1, ...above) + 1
    levels.set(id, found)
    return found
  }
  for (const { id } of domains) if (edges.some((e) => e.top === id || e.bottom === id)) level(id)
  return levels
}

/** Réordonne chaque ligne selon ses voisines et garde l'ordre où les flux se croisent le moins. */
function reduceCrossings(rows: Node[][]): Node[][] {
  let current = rows
  let best = rows
  for (let pass = 0; pass < 8 && crossings(best) > 0; pass++) {
    const downwards = pass % 2 === 0
    const rank = new Map<Node, number>()
    const remember = (row: Node[]) => row.forEach((node, i) => rank.set(node, (i + 0.5) / row.length))
    current.forEach(remember)
    const next = current.map((row) => [...row])
    for (const row of downwards ? next : [...next].reverse()) {
      const wish = new Map(
        row.map((node) => {
          const near = downwards ? node.up : node.down
          return [node, near.length ? mean(near.map((n) => rank.get(n)!)) : rank.get(node)!]
        }),
      )
      row.sort((a, b) => wish.get(a)! - wish.get(b)!)
      remember(row)
    }
    current = next
    if (crossings(current) < crossings(best)) best = current
  }
  return best.map((row) => [...row])
}

function crossings(rows: Node[][]): number {
  let total = 0
  for (const [i, row] of rows.entries()) {
    const below = rows[i + 1] ?? []
    const ends = row.flatMap((node) => node.down.map((n) => below.indexOf(n)).sort((a, b) => a - b))
    ends.forEach((end, j) => (total += ends.slice(j + 1).filter((other) => other < end).length))
  }
  return total
}

const mean = (values: number[]) => values.reduce((sum, value) => sum + value, 0) / values.length
const center = (node: Node) => node.x + node.width / 2

/** Place une ligne bout à bout, centrée sur zéro. */
function pack(row: Node[]) {
  const width = row.reduce((sum, node) => sum + node.width + COLUMN_GAP, -COLUMN_GAP)
  let x = -width / 2
  for (const node of row) {
    node.x = x
    x += node.width + COLUMN_GAP
  }
}

/** Rapproche chaque élément de ses voisins du dessus et du dessous, sans changer l'ordre. */
function align(rows: Node[][]) {
  rows.forEach(pack)
  for (let pass = 0; pass < 6; pass++) {
    for (const row of pass % 2 ? [...rows].reverse() : rows) {
      const wishes = row.map((node) => mean([...node.up, ...node.down].map(center)) - node.width / 2)
      let free = -Infinity
      row.forEach((node, i) => {
        node.x = Math.max(wishes[i]!, free)
        free = node.x + node.width + COLUMN_GAP
      })
      const shift = mean(row.map((node, i) => wishes[i]! - node.x))
      for (const node of row) node.x += shift
    }
  }
  // Recentré sur zéro, comme les lignes qui seront ajoutées ensuite.
  const all = rows.flat()
  if (!all.length) return
  const left = Math.min(...all.map((node) => node.x))
  const right = Math.max(...all.map((node) => node.x + node.width))
  for (const node of all) node.x -= (left + right) / 2
}

/** Donne à chaque ligne sa hauteur, et ramène le tout dans un cadre qui part de zéro. */
function settle(rows: Node[][]): { width: number; height: number } {
  const all = rows.flat()
  const left = Math.min(...all.map((node) => node.x))
  let y = 0
  for (const row of rows) {
    const height = Math.max(...row.map((node) => node.height))
    for (const node of row) {
      node.x -= left
      node.y = y + (height - node.height) / 2
    }
    y += height + ROW_GAP
  }
  return { width: Math.max(...all.map((node) => node.x + node.width)), height: y - ROW_GAP }
}

/** Le tracé d'un flux, de haut en bas, interrompu par son étiquette et droit près de la pointe. */
function trace(chain: Node[], upward: boolean): string {
  const last = chain.length - 2
  const parts = chain.slice(1).map((to, i) => {
    const from = chain[i]!
    const x1 = port(from, from.down, to)
    const x2 = port(to, to.up, from)
    let y1 = from.y + from.height
    let y2 = to.y
    let start = i === 0 || from.height > 0 ? `M${x1} ${y1}` : ''
    let end = ''
    if (upward && i === 0) {
      start = `M${x1} ${y1 + HEAD}V${y1 + HEAD + STRAIGHT}`
      y1 += HEAD + STRAIGHT
    }
    if (!upward && i === last) {
      end = `V${y2 - HEAD}`
      y2 -= HEAD + STRAIGHT
    }
    const middle = (y1 + y2) / 2
    return `${start}C${x1} ${middle} ${x2} ${middle} ${x2} ${y2}${end}`
  })
  return parts.join('')
}

/** La pointe de la flèche, contre la boîte qui reçoit les données. */
function head(chain: Node[], upward: boolean): string {
  const [box, next] = upward ? [chain[0]!, chain[1]!] : [chain.at(-1)!, chain.at(-2)!]
  const x = port(box, upward ? box.down : box.up, next)
  return upward
    ? `M${x} ${box.y + box.height}l-5 ${HEAD}h10z`
    : `M${x} ${box.y}l-5 -${HEAD}h10z`
}
/** Répartit les arrivées et les départs le long d'une boîte, dans l'ordre des autres bouts. */
function port(node: Node, ends: Node[], end: Node): number {
  const sorted = [...ends].sort((a, b) => center(a) - center(b))
  return node.x + (node.width * (sorted.indexOf(end) + 1)) / (sorted.length + 1)
}
