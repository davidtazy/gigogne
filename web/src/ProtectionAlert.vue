<script setup lang="ts">
import { count, type PageData } from './page-data'

const props = defineProps<{ data: PageData }>()

const concerned = props.data.domains.flatMap((domain) =>
  domain.components
    .filter((component) => component.protection)
    .map(({ name, protection }) => ({ name: `${domain.name} / ${name}`, protected: protection!.length > 0 })),
)
const unprotected = concerned.filter((component) => !component.protected)
</script>

<template>
  <p v-if="data.unlinked" class="unknown" data-unprotected>
    Protection du code modifié : inconnue, aucun scénario n'est relié à un composant
  </p>
  <div v-else-if="unprotected.length" class="alert" data-unprotected>
    <strong>{{ count(unprotected.length, 'composant') }} modifié{{ unprotected.length > 1 ? 's' : '' }} sans protection</strong>
    <p>Aucun scénario n'est relié à ces composants.</p>
    <ul>
      <li v-for="{ name } in unprotected" :key="name">{{ name }}</li>
    </ul>
  </div>
  <p v-else-if="concerned.length" data-unprotected>
    Protection du code modifié : chaque composant a un scénario relié (liens déclarés, pas mesurés)
  </p>
</template>

<style scoped>
p {
  margin: 0.15rem 0;
  color: var(--soft);
}
.unknown {
  color: var(--alert);
}
.alert {
  margin: 0.5rem 0;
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
li {
  font-weight: 600;
  overflow-wrap: anywhere;
}
</style>
