<script setup lang="ts">
import { nextTick, provide, ref } from 'vue'
import ComponentBox from './ComponentBox.vue'
import DomainDiagram from './DomainDiagram.vue'
import FileList from './FileList.vue'
import GapList from './GapList.vue'
import logo from './logo.png?inline'
import MapBox from './MapBox.vue'
import NonRegression from './NonRegression.vue'
import PlanBudget from './PlanBudget.vue'
import ProtectionAlert from './ProtectionAlert.vue'
import ScenarioList from './ScenarioList.vue'
import WorkDescription from './WorkDescription.vue'
import { changedFiles, count, diffsKey, scenarioSummary, statusSummary, testSummary, type PageData, type PageDomain } from './page-data'

const props = defineProps<{ data: PageData }>()
provide(diffsKey, props.data.diffs ?? {})

const components = props.data.domains.flatMap((domain) => domain.components)
const changed = components.filter(({ status }) =>
  props.data.plan ? status.startsWith('planned') : status !== 'unchanged',
).length
/** « 2 composants changés », ou « prévus » avant le code. */
const touched = `${count(changed, 'composant')} ${count(changed, props.data.plan ? 'prévu' : 'changé').split(' ')[1]}`
const unmapped = changedFiles(props.data.unmapped).length
const scenarios = props.data.scenarios && scenarioSummary(props.data.scenarios)
const tests = testSummary(props.data)
const flows = props.data.unreadable_map
  ? `non comparés, la carte de ${props.data.unreadable_map} est illisible`
  : statusSummary((props.data.flows ?? []).map((flow) => flow.status))
const alerts = props.data.results?.regressions.length || props.data.results?.outdated.length

// Un schéma sans responsabilité ni flux répéterait les boîtes ; avec un seul domaine, il n'apprend rien.
const diagram =
  props.data.domains.length > 1 &&
  (props.data.flows?.length || props.data.domains.some((domain) => domain.responsibility))

const details = ref<HTMLElement>()
const boxes = new Map<string, { open: () => void }>()

/** Ouvre le domaine choisi dans le schéma, même s'il n'a pas changé, et y emmène le lecteur. */
async function showDetails(id: string) {
  boxes.get(id)?.open()
  await nextTick()
  const rank = props.data.domains.findIndex((domain) => domain.id === id)
  const box = details.value?.children[rank]
  box?.scrollIntoView?.({ block: 'start' })
  box?.querySelector('button')?.focus({ preventScroll: true })
}

/** Sans carte, le domaine et son composant sont une même chose : une boîte suffit. */
function onlyComponent(domain: PageDomain) {
  const [first, ...others] = domain.components
  return first && others.length === 0 && first.name === domain.name ? first : undefined
}
</script>

<template>
  <main>
    <header>
      <img :src="logo" alt="Gigogne" width="48" height="48" />
      <h1>{{ data.plan ? 'Ce qui est prévu' : 'Ce qui a changé' }}</h1>
      <p v-for="goal in (data.plan ?? data.summary)?.goals" :key="goal" class="goal">{{ goal }}</p>
      <WorkDescription v-if="data.plan" :planned="data.plan.work" />
      <p>
        {{ data.branch ? 'Branche' : 'Commit' }} <code>{{ data.branch ?? data.after }}</code>,
        {{ data.branch ? 'comparée' : 'comparé' }} à <code>{{ data.before }}</code>
      </p>
      <p v-if="changed === 0 && unmapped === 0">{{ data.plan ? 'Aucun composant prévu.' : 'Aucun changement.' }}</p>
      <p v-else-if="components.length > 1">
        {{ touched }} sur {{ components.length }}
      </p>
      <p v-if="flows">Flux : {{ flows }}</p>
      <p v-if="scenarios">
        Scénarios : <a href="#scenarios">{{ scenarios }}</a>
      </p>
      <p v-if="tests">
        Tests : <a v-if="scenarios || alerts" href="#scenarios">{{ tests }}</a>
        <template v-else>{{ tests }}</template>
      </p>
      <p v-else-if="scenarios && !data.plan">Tests : aucun résultat fourni</p>
      <NonRegression v-if="data.results?.existing" :existing="data.results.existing" />
      <ProtectionAlert :data="data" />
      <GapList v-if="data.gaps" :gaps="data.gaps" />
      <PlanBudget v-if="data.plan" :budget="data.plan.budget" />
    </header>

    <WorkDescription v-if="data.summary" :summary="data.summary" />

    <section v-if="unmapped" class="unmapped" data-unmapped>
      <h2>Non rangé</h2>
      <p>Ces fichiers ont changé, mais aucun composant de la carte ne les couvre.</p>
      <FileList :files="data.unmapped" />
    </section>

    <h2 v-if="scenarios || alerts || diagram">L'architecture</h2>
    <DomainDiagram
      v-if="diagram"
      :domains="data.domains"
      :flows="data.flows ?? []"
      @select="showDetails"
    />
    <h3 v-if="diagram">Dans chaque domaine</h3>
    <div ref="details" class="domains">
      <template v-for="domain in data.domains" :key="domain.id">
        <ComponentBox v-if="onlyComponent(domain)" :component="onlyComponent(domain)!" />
        <MapBox
          v-else
          :ref="(box) => box && boxes.set(domain.id, box as InstanceType<typeof MapBox>)"
          :name="domain.name"
          :status="domain.status"
          :detail="count(domain.components.length, 'composant')"
          :open="domain.status !== 'unchanged'"
          openable
        >
          <div class="components">
            <ComponentBox
              v-for="component in domain.components"
              :key="component.id"
              :component="component"
            />
          </div>
        </MapBox>
      </template>
    </div>
    <ScenarioList
      v-if="scenarios || alerts"
      :scenarios="data.scenarios"
      :results="data.results"
    />
  </main>
</template>

<style scoped>
main {
  display: grid;
  /* Sans minimum, un contenu large élargirait toute la page. */
  grid-template-columns: minmax(0, 1fr);
  gap: 0.75rem;
  max-width: 60rem;
  margin: 0 auto;
  padding: 2rem 1rem 4rem;
}
header {
  margin-bottom: 0.75rem;
}
img {
  display: block;
  margin-bottom: 0.75rem;
  border-radius: 10px;
}
h1 {
  margin: 0 0 0.35rem;
  font-size: 1.6rem;
  line-height: 1.25;
}
main > h2 {
  margin: 0.25rem 0 0;
  font-size: 1.2rem;
}
a {
  color: inherit;
}
code {
  overflow-wrap: anywhere;
}
p.goal {
  margin-bottom: 0.5rem;
  color: var(--text);
  font-size: 1.1rem;
}
p {
  margin: 0.15rem 0;
  color: var(--soft);
}
code {
  color: var(--text);
  overflow-wrap: anywhere;
}
.domains {
  display: grid;
  /* Sans minimum, un diff ouvert élargirait toute la page. */
  grid-template-columns: minmax(0, 1fr);
  gap: 0.75rem;
}
h3 {
  margin: 0.75rem 0 0;
  font-size: 1rem;
  font-weight: 600;
}
.components {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr));
  align-items: start;
  gap: 0.6rem;
}
/* Du code se lit mal dans une demi-largeur. */
.components > :deep(:has([data-diff])) {
  grid-column: 1 / -1;
}
.unmapped {
  padding: 0.75rem 0.9rem;
  border: 1px solid var(--alert);
  border-radius: 8px;
}
.unmapped h2 {
  margin: 0;
  color: var(--alert);
  font-size: 1rem;
}
.unmapped p {
  margin-bottom: 0.5rem;
}
</style>
