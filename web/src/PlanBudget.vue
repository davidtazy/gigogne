<script setup lang="ts">
import { count, type PagePlan } from './page-data'

const props = defineProps<{ budget: PagePlan['budget'] }>()

const { domains, components, scenarios } = props.budget
const shares = [
  { ...domains, noun: 'domaine' },
  { ...components, noun: 'composant' },
  { ...scenarios, noun: 'scénario' },
]
</script>

<template>
  <div class="budget" data-budget>
    <span>Budget mental :</span>
    <ul>
      <li v-for="{ used, limit, noun } in shares" :key="noun" :class="{ over: used > limit }">{{ count(used, noun) }} sur {{ limit }}{{ used > limit ? ', dépassé' : '' }}</li>
    </ul>
  </div>
</template>

<style scoped>
.budget {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 0.35rem 0.6rem;
  margin-top: 0.6rem;
  color: var(--soft);
}
ul {
  display: flex;
  flex-wrap: wrap;
  gap: 0.35rem;
  margin: 0;
  padding: 0;
  list-style: none;
}
li {
  padding: 0.05rem 0.55rem;
  border: 1px solid var(--line);
  border-radius: 999px;
  color: var(--text);
}
.over {
  border-color: var(--alert);
  color: var(--alert);
  font-weight: 600;
}
</style>
