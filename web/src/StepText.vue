<script setup lang="ts">
import { computed } from 'vue'
import NamedValue from './NamedValue.vue'
import { splitValues, type NamedValue as Value } from './step-text'

/** `former` : la même phrase, avec ses anciennes valeurs. */
const props = defineProps<{ text: string; former?: string }>()

const parts = computed(() => {
  const former = props.former === undefined ? [] : splitValues(props.former)
  return splitValues(props.text).map((part, i) => {
    if (typeof part === 'string') return { text: part }
    const old = former[i] as Value | undefined
    return { value: part, old: old && old.value !== part.value ? old : undefined }
  })
})
</script>

<template>
  <template v-for="(part, i) in parts" :key="i"
    ><template v-if="part.value"
      ><template v-if="part.old"
        ><NamedValue :value="part.old" change="removed" />{{ ' '
        }}<NamedValue :value="part.value" change="added" /></template
      ><NamedValue v-else :value="part.value" /></template
    ><template v-else>{{ part.text }}</template></template
  >
</template>
