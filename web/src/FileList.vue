<script setup lang="ts">
import { inject, ref } from 'vue'
import DiffView from './DiffView.vue'
import { changedFiles, diffsKey, type FileDiff, type PageFiles } from './page-data'
import StatusTag from './StatusTag.vue'

const props = defineProps<{ files: PageFiles }>()

const diffs = inject(diffsKey, {})
const files = changedFiles(props.files).map((file) => ({ ...file, ...split(file.path), diff: diffs[file.path] }))
/** Les fichiers dont le diff est ouvert. */
const opened = ref(new Set<string>())

/** Le dossier est affiché en retrait, le nom du fichier en clair. */
function split(path: string) {
  const end = path.lastIndexOf('/') + 1
  return { folder: path.slice(0, end), name: path.slice(end) }
}

function toggle(path: string) {
  if (!opened.value.delete(path)) opened.value.add(path)
}

/** « +2 −1 ». Rien pour un fichier qui n'est pas du texte. */
function counts({ added, removed }: FileDiff) {
  return [
    { kind: 'added', text: `+${added}`, label: 'lignes ajoutées', shown: added > 0 },
    { kind: 'deleted', text: `−${removed}`, label: 'lignes retirées', shown: removed > 0 },
  ].filter(({ shown }) => shown)
}
</script>

<template>
  <ul>
    <li v-for="file in files" :key="file.path + file.status" :class="file.status" :data-file="file.path">
      <component
        :is="file.diff ? 'button' : 'div'"
        class="row"
        :type="file.diff ? 'button' : undefined"
        :aria-expanded="file.diff ? opened.has(file.path) : undefined"
        @click="file.diff && toggle(file.path)"
      >
        <span v-if="file.diff" class="chevron" :class="{ turned: opened.has(file.path) }" aria-hidden="true">›</span>
        <span class="path"
          ><span class="folder">{{ file.folder }}</span
          >{{ file.name }}</span
        >
        <span v-if="file.diff && counts(file.diff).length" class="counts" data-counts>
          <template v-for="({ kind, text, label }, i) in counts(file.diff)" :key="kind"
            >{{ i ? ' ' : '' }}<span :class="kind" :title="label">{{ text }}</span></template
          >
        </span>
        <StatusTag :status="file.status" />
      </component>
      <DiffView v-if="file.diff && opened.has(file.path)" :diff="file.diff" :file="file.path" :status="file.status" />
    </li>
  </ul>
</template>

<style scoped>
ul {
  list-style: none;
  margin: 0;
  padding: 0;
}
li {
  border-top: 1px solid var(--line);
}
.row {
  all: unset;
  box-sizing: border-box;
  display: flex;
  align-items: baseline;
  gap: 0.6rem;
  width: 100%;
  padding: 0.35rem 0;
}
button.row {
  cursor: pointer;
}
button.row:hover {
  background: var(--hover);
}
button.row:focus-visible {
  outline: 2px solid currentColor;
  outline-offset: 2px;
}
.chevron {
  transition: transform 0.12s;
}
.chevron.turned {
  transform: rotate(90deg);
}
.path {
  flex: 1;
  font-family: ui-monospace, 'Cascadia Code', Menlo, Consolas, monospace;
  font-size: 0.85rem;
  overflow-wrap: anywhere;
}
.folder {
  color: var(--soft);
}
.deleted .path {
  text-decoration: line-through;
}
.counts {
  font-size: 0.85rem;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}
.counts span {
  color: var(--status);
}
@media (prefers-reduced-motion: reduce) {
  .chevron {
    transition: none;
  }
}
</style>
