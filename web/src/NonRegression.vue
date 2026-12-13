<script setup lang="ts">
import { count, type ExistingScenario, type PageExisting } from './page-data'

const props = defineProps<{ existing: PageExisting }>()

/** Au-delà, la liste est repliée : elle cacherait le reste de la page. */
const MAX_OPEN = 5

const { total, passed, untested, test_changed: testChanged } = props.existing
const plural = (quantity: number) => (quantity > 1 ? 's' : '')
const answer = total
  ? `${count(passed, 'comportement')} existant${plural(passed)} sur ${total} réussi${plural(passed)}`
  : "aucun scénario n'existait avant"
const name = ({ id, title }: ExistingScenario) => [id, title].filter(Boolean).join(' ')
</script>

<template>
  <p :class="{ missing: passed < total }" data-existing>Non-régression : {{ answer }}</p>
  <div v-if="untested.length" class="alert" data-untested>
    <details :open="untested.length <= MAX_OPEN">
      <summary>
        {{ count(untested.length, 'comportement') }} existant{{ plural(untested.length) }}
        non vérifié{{ plural(untested.length) }} par un test
      </summary>
      <ul>
        <li v-for="(scenario, rank) in untested" :key="rank">{{ name(scenario) }}</li>
      </ul>
    </details>
  </div>
  <div v-if="testChanged.length" class="alert" data-test-changed>
    <details :open="testChanged.length <= MAX_OPEN">
      <summary>
        {{ count(testChanged.length, 'comportement') }} existant{{ plural(testChanged.length) }}
        dont le test a changé
      </summary>
      <ul>
        <li v-for="(scenario, rank) in testChanged" :key="rank"
          ><b>{{ name(scenario) }}</b> : test modifié{{ scenario.shared ? ' (partie commune du fichier)' : '' }}, à justifier</li
        >
      </ul>
    </details>
  </div>
</template>

<style scoped>
p {
  margin: 0.15rem 0;
  color: var(--soft);
}
.missing {
  color: var(--alert);
}
.alert {
  margin: 0.5rem 0;
  padding: 0.6rem 0.9rem;
  border: 1px solid var(--alert);
  border-radius: 8px;
}
summary {
  color: var(--alert);
  font-weight: 600;
  cursor: pointer;
}
ul {
  margin: 0.25rem 0 0;
  padding: 0;
  list-style: none;
}
li {
  overflow-wrap: anywhere;
}
b {
  font-weight: 600;
}
</style>
