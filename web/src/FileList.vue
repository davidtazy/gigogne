<script setup lang="ts">
import { changedFiles, type PageFiles } from './page-data'
import StatusTag from './StatusTag.vue'

defineProps<{ files: PageFiles }>()

/** Le dossier est affiché en retrait, le nom du fichier en clair. */
function split(path: string) {
  const end = path.lastIndexOf('/') + 1
  return { folder: path.slice(0, end), name: path.slice(end) }
}
</script>

<template>
  <ul>
    <li v-for="file in changedFiles(files)" :key="file.path + file.status" :class="file.status">
      <span class="path"
        ><span class="folder">{{ split(file.path).folder }}</span
        >{{ split(file.path).name }}</span
      >
      <StatusTag :status="file.status" />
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
  display: flex;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.35rem 0;
  border-top: 1px solid var(--line);
}
.path {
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
</style>
