<script setup lang="ts">
import { protectionSummary, type LinkedScenario } from './page-data'

const props = defineProps<{ scenarios: LinkedScenario[] }>()

const missing = !props.scenarios.length || props.scenarios.some(({ outcome }) => outcome && outcome !== 'passed')
const results = { passed: 'réussi', failed: 'échoué', untested: 'non testé', outdated: 'à relancer' }
</script>

<template>
  <p v-if="!scenarios.length" class="protection missing" data-protection>Protection : aucun scénario relié</p>
  <details v-else class="protection" :class="{ missing }" data-protection>
    <summary>Scénarios reliés : {{ protectionSummary(scenarios) }}</summary>
    <ul>
      <li v-for="(scenario, rank) in scenarios" :key="rank">
        {{ [scenario.id, scenario.title].filter(Boolean).join(' ')
        }}{{ scenario.outcome ? ` : ${results[scenario.outcome]}` : '' }}
      </li>
    </ul>
  </details>
</template>

<style scoped>
.protection {
  margin: 0;
  padding: 0 0.9rem 0.65rem;
  color: var(--soft);
  font-size: 0.875rem;
}
summary {
  cursor: pointer;
}
p.missing,
.missing summary {
  color: var(--alert);
}
ul {
  margin: 0.25rem 0 0;
  padding-left: 1.2rem;
}
li {
  overflow-wrap: anywhere;
}
</style>
