<script setup lang="ts">
import { count, type FileDiff, type Hunk, type Status } from './page-data'

const props = defineProps<{ diff: FileDiff; file: string; status: Status }>()

const kinds: Record<string, { sign: string; kind: string }> = {
  '+': { sign: '+', kind: 'added' },
  '-': { sign: '−', kind: 'deleted' },
}

/** Chaque ligne avec ses numéros, s'ils sont connus. */
function numbered({ old, new: next, lines }: Hunk) {
  return lines.map((line) => {
    const { sign, kind } = kinds[line[0]!] ?? { sign: '', kind: '' }
    return {
      before: kind === 'added' || old === undefined ? '' : old++,
      after: kind === 'deleted' || next === undefined ? '' : next++,
      sign,
      kind,
      text: line.slice(1),
    }
  })
}

const hunks = props.diff.hunks.map(numbered)
const empty = props.diff.unreadable
  ? "Ce fichier n'est pas du texte : son contenu ne peut pas être affiché."
  : props.status === 'modified'
    ? 'Seules les fins de ligne ont changé.'
    : 'Ce fichier est vide.'
</script>

<template>
  <div data-diff>
    <p v-if="!hunks.length">{{ empty }}</p>
    <div v-else class="scroll" role="region" :aria-label="`Diff de ${file}`" tabindex="0">
      <table>
        <tbody v-for="(hunk, i) in hunks" :key="i">
          <tr v-for="(line, j) in hunk" :key="j" :class="line.kind">
            <td class="number">{{ line.before }}</td>
            <td class="number">{{ line.after }}</td>
            <td class="sign">{{ line.sign }}</td>
            <td class="text">{{ line.text }}</td>
          </tr>
        </tbody>
      </table>
    </div>
    <p v-if="diff.hidden">
      Diff trop long : {{ count(diff.hidden, 'ligne') }} {{ count(diff.hidden, 'cachée').split(' ')[1] }}.
    </p>
  </div>
</template>

<style scoped>
.scroll {
  overflow-x: auto;
  margin: 0.15rem 0 0.6rem;
  border: 1px solid var(--line);
  border-radius: 6px;
  background: var(--background);
}
.scroll:focus-visible {
  outline: 2px solid currentColor;
  outline-offset: 2px;
}
table {
  width: 100%;
  border-collapse: collapse;
  font-family: ui-monospace, 'Cascadia Code', Menlo, Consolas, monospace;
  font-size: 0.8rem;
  line-height: 1.5;
  tab-size: 4;
}
tbody + tbody {
  border-top: 1px dashed var(--line);
}
td {
  padding: 0;
  white-space: pre;
}
.number {
  width: 1%;
  min-width: 2rem;
  padding: 0 0.4rem;
  color: var(--soft);
  text-align: right;
}
.sign {
  width: 1%;
  padding: 0 0.4rem;
  color: var(--status);
  font-weight: 600;
}
/* Copier des lignes ne doit copier que le code. */
.number,
.sign {
  user-select: none;
}
.text {
  padding-right: 0.6rem;
}
tr.added,
tr.deleted {
  background: color-mix(in srgb, var(--status) 14%, transparent);
}
p {
  margin: 0.15rem 0 0.6rem;
  color: var(--soft);
  font-size: 0.875rem;
}
</style>
