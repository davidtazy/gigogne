<script setup lang="ts">
import type { PageSummary } from './page-data'

/** Les travaux prévus, avant le code ; ou ce que l'agent dit avoir fait, après. */
const props = defineProps<{ planned?: string[]; summary?: PageSummary }>()

const { done = [], not_done: notDone = [], unreadable } = props.summary ?? {}
const isSilent = !done.length && !notDone.length
</script>

<template>
  <section v-if="summary" data-work>
    <h2>Ce que l'agent dit avoir fait</h2>
    <p v-if="unreadable" class="alert">Description illisible : {{ unreadable }}</p>
    <p v-else-if="isSilent" class="alert">L'agent n'a pas décrit ce qu'il a fait.</p>
    <ul v-if="done.length">
      <li v-for="line in done" :key="line">{{ line }}</li>
    </ul>
    <template v-if="notDone.length">
      <h3>Pas fait, d'après l'agent</h3>
      <ul>
        <li v-for="line in notDone" :key="line">{{ line }}</li>
      </ul>
    </template>
    <p v-if="!isSilent">Écrit par l'agent, non vérifié par Gigogne.</p>
  </section>
  <section v-else-if="planned?.length" data-work>
    <h2>Ce que l'agent va faire</h2>
    <ul>
      <li v-for="line in planned" :key="line">{{ line }}</li>
    </ul>
  </section>
</template>

<style scoped>
section {
  margin: 0.5rem 0;
  padding: 0.75rem 0.9rem;
  border: 1px solid var(--line);
  border-radius: 8px;
}
h2,
h3 {
  margin: 0;
  font-size: 1rem;
}
h3 {
  margin-top: 0.6rem;
}
ul {
  margin: 0.35rem 0;
  padding-left: 1.2rem;
}
li {
  margin: 0.2rem 0;
  overflow-wrap: anywhere;
}
p {
  margin: 0.35rem 0 0;
  color: var(--soft);
  overflow-wrap: anywhere;
}
.alert {
  color: var(--alert);
}
</style>
