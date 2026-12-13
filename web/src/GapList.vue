<script setup lang="ts">
import { count, type GapKind, type PageGaps } from './page-data'

const props = defineProps<{ gaps: PageGaps }>()

const labels: Record<GapKind, string> = {
  unannounced_component: 'Non annoncé',
  unchanged_component: 'Annoncé, inchangé',
  unannounced_scenario: 'Scénario non annoncé',
  missing_scenario: 'Scénario annoncé, absent',
}
const { unknown, found } = props.gaps
const answer = unknown ? `non calculés, ${unknown}` : 'aucun'
</script>

<template>
  <div v-if="found.length" class="alert" data-gaps>
    <strong>{{ count(found.length, 'écart') }} avec l'intention</strong>
    <ul>
      <li v-for="{ kind, name } in found" :key="kind + name">{{ labels[kind] }} : <b>{{ name }}</b></li>
    </ul>
  </div>
  <p v-else :class="{ unknown }" data-gaps>Écarts avec l'intention : {{ answer }}</p>
</template>

<style scoped>
.alert {
  margin-top: 0.75rem;
  padding: 0.6rem 0.9rem;
  border: 1px solid var(--alert);
  border-radius: 8px;
}
strong {
  color: var(--alert);
}
ul {
  margin: 0.25rem 0 0;
  padding: 0;
  list-style: none;
}
b {
  font-weight: 600;
  overflow-wrap: anywhere;
}
p {
  margin: 0.15rem 0;
  color: var(--soft);
}
.unknown {
  color: var(--alert);
}
</style>
