import type { PageLine } from './page-data'

/** Une valeur et son nom métier, écrits `[import maximal = 1000 W]` dans un scénario. */
export type NamedValue = { name: string; value: string }

/** Coupe une ligne de scénario en textes simples et valeurs nommées, dans l'ordre. */
export function splitValues(text: string): (string | NamedValue)[] {
  const parts: (string | NamedValue)[] = []
  let end = 0
  for (const match of text.matchAll(/\[([^[\]=]*[^[\]=\s]) = ([^[\]\s][^[\]]*)\]/g)) {
    if (match.index > end) parts.push(text.slice(end, match.index))
    parts.push({ name: match[1]!.trim(), value: match[2]!.trim() })
    end = match.index + match[0].length
  }
  if (end < text.length) parts.push(text.slice(end))
  return parts
}

/** Une ligne de scénario. `former` : la même phrase, avec ses anciennes valeurs. */
export type ShownLine = PageLine & { former?: string }

/** Réunit l'avant et l'après d'une phrase dont seules les valeurs nommées ont changé. */
export function joinValueChanges(lines: PageLine[]): ShownLine[] {
  const shown: ShownLine[] = []
  let removed: PageLine[] = []
  let added: PageLine[] = []
  const flush = () => {
    let fresh: PageLine[] = []
    for (const line of added) {
      const rank = removed.findIndex((old) => onlyValuesDiffer(old.text, line.text))
      if (rank < 0) {
        fresh.push(line)
        continue
      }
      // Entre deux phrases réunies, les lignes retirées viennent avant les nouvelles.
      const former = removed[rank]!.text
      shown.push(...removed.slice(0, rank), ...fresh)
      shown.push({ status: 'unchanged', text: line.text, former })
      removed = removed.slice(rank + 1)
      fresh = []
    }
    shown.push(...removed, ...fresh)
    removed = []
    added = []
  }
  for (const line of lines) {
    if (line.status === 'removed') removed.push(line)
    else if (line.status === 'added') added.push(line)
    else {
      flush()
      shown.push(line)
    }
  }
  flush()
  return shown
}

function onlyValuesDiffer(before: string, after: string): boolean {
  const frame = (text: string) =>
    JSON.stringify(splitValues(text).map((part) => (typeof part === 'string' ? part : [part.name])))
  return before !== after && frame(before) === frame(after)
}