<script setup lang="ts">
import MapBox from './MapBox.vue'
import type { PageScenario, PageScenarios } from './page-data'

defineProps<{ scenarios: PageScenarios }>()

// Les signes n'ont de sens que pour l'avant et l'après d'un scénario modifié.
function tagOf(scenario: PageScenario, line: PageScenario['lines'][number]) {
  if (scenario.status !== 'modified' || line.status === 'unchanged') return 'span'
  return line.status === 'removed' ? 'del' : 'ins'
}
</script>

<template>
  <section id="scenarios">
    <h2>Les scénarios</h2>

    <div v-if="scenarios.unreadable.length" class="unreadable" data-unreadable>
      <h3>Illisible</h3>
      <p>Gigogne n'a pas pu lire ces fichiers. Leurs scénarios ne sont pas affichés.</p>
      <ul>
        <li v-for="file in scenarios.unreadable" :key="file.file">
          <code>{{ file.file }}</code> : {{ file.reason }}
        </li>
      </ul>
    </div>

    <div v-for="feature in scenarios.features" :key="feature.name" class="feature">
      <h3>{{ feature.name }}</h3>
      <MapBox
        v-for="(scenario, rank) in feature.scenarios"
        :key="rank"
        :name="scenario.title"
        :prefix="scenario.id ?? undefined"
        :status="scenario.status"
        detail=""
        :open="scenario.status !== 'added'"
        :openable="scenario.lines.length > 0"
      >
        <div class="lines">
          <component :is="tagOf(scenario, line)" v-for="(line, i) in scenario.lines" :key="i">{{
            line.text
          }}</component>
        </div>
      </MapBox>
    </div>
  </section>
</template>

<style scoped>
/* Par identifiant : « section » atteindrait aussi les boîtes. */
#scenarios,
.feature {
  display: grid;
  gap: 0.6rem;
}
#scenarios {
  gap: 1rem;
  margin-top: 1.25rem;
}
h2,
h3,
p {
  margin: 0;
}
h2 {
  font-size: 1.2rem;
}
h3 {
  font-size: 1rem;
  font-weight: 600;
}
.lines > * {
  display: block;
  padding: 0.15rem 0.5rem 0.15rem 1.6rem;
  border-radius: 4px;
  color: var(--text);
  overflow-wrap: anywhere;
  text-decoration: none;
  white-space: pre-wrap;
}
.lines > del,
.lines > ins {
  position: relative;
  color: var(--line-color);
  background: color-mix(in srgb, var(--line-color) 10%, transparent);
}
.lines > del {
  --line-color: light-dark(#b3261e, #ff8a80);
}
.lines > ins {
  --line-color: light-dark(#1a7f45, #5cc98a);
}
.lines > del::before,
.lines > ins::before {
  position: absolute;
  left: 0.5rem;
  content: '+';
}
.lines > del::before {
  content: '−';
}
.unreadable {
  padding: 0.75rem 0.9rem;
  border: 1px solid var(--alert);
  border-radius: 8px;
}
.unreadable h3 {
  color: var(--alert);
}
.unreadable p {
  color: var(--soft);
}
.unreadable ul {
  margin: 0.5rem 0 0;
  padding-left: 1.2rem;
}
.unreadable code {
  overflow-wrap: anywhere;
}
</style>
