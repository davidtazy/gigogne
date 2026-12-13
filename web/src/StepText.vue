<script setup lang="ts">
import { computed } from 'vue'
import { splitValues } from './step-text'

const props = defineProps<{ text: string }>()
const parts = computed(() => splitValues(props.text))
</script>

<template>
  <template v-for="(part, i) in parts" :key="i"
    ><template v-if="typeof part === 'string'">{{ part }}</template
    ><span v-else class="value" data-value
      ><span class="name" data-name>{{ part.name }}</span
      >{{ ' ' }}<strong>{{ part.value }}</strong></span
    ></template
  >
</template>

<style scoped>
/* La couleur du texte alentour, pour rester lisible dans une ligne ajoutée ou retirée. */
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
}
.name {
  font-size: 0.8em;
  opacity: 0.8;
}
strong {
  font-weight: 650;
}
</style>
