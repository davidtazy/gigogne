<script setup lang="ts">
import type { NamedValue } from './step-text'

/** Sans `change`, la valeur garde la couleur du texte qui l'entoure. */
defineProps<{ value: NamedValue; change?: 'removed' | 'added' }>()

const tags = { removed: 'del', added: 'ins' }
</script>

<template>
  <component :is="change ? tags[change] : 'span'" class="value" :class="change" data-value
    ><span class="name" data-name>{{ value.name }}</span
    >{{ ' ' }}<strong>{{ value.value }}</strong></component
  >
</template>

<style scoped>
.value {
  /* D'un seul bloc : une valeur ne se coupe pas en fin de ligne. */
  display: inline-block;
  max-width: 100%;
  box-sizing: border-box;
  padding: 0 0.45rem;
  border: 1px solid color-mix(in srgb, currentColor 22%, transparent);
  border-radius: 6px;
  background: color-mix(in srgb, currentColor 7%, transparent);
  line-height: 1.4;
  overflow-wrap: anywhere;
  text-decoration: none;
}
.removed {
  color: light-dark(#b3261e, #ff8a80);
}
/* Barrée : la couleur ne suffit pas à tout le monde. */
.removed strong {
  text-decoration: line-through;
}
.added {
  color: light-dark(#1a7f45, #5cc98a);
}
.name {
  font-size: 0.8em;
  opacity: 0.8;
}
strong {
  font-weight: 650;
}
</style>
