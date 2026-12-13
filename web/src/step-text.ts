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
