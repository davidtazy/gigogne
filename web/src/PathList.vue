<script setup lang="ts">
defineProps<{ paths: { added: string[]; removed: string[] } }>()
</script>

<template>
  <div class="paths" data-paths>
    <p>Ce que couvre ce composant dans la carte :</p>
    <ul>
      <li v-for="path in paths.removed" :key="path" class="deleted">
        <span class="path">{{ path }}</span> <span class="change">− retiré</span>
      </li>
      <li v-for="path in paths.added" :key="path" class="added">
        <span class="path">{{ path }}</span> <span class="change">+ ajouté</span>
      </li>
    </ul>
  </div>
</template>

<style scoped>
.paths {
  padding: 0 0.9rem 0.75rem;
  font-size: 0.875rem;
}
p {
  margin: 0 0 0.25rem;
  color: var(--soft);
}
ul {
  list-style: none;
  margin: 0;
  padding: 0;
}
li {
  display: flex;
  justify-content: space-between;
  gap: 1rem;
  color: var(--status);
}
.path {
  font-family: ui-monospace, 'Cascadia Code', Menlo, Consolas, monospace;
  overflow-wrap: anywhere;
}
.change {
  white-space: nowrap;
}
</style>
