<script setup lang="ts">
import type { Outcome } from './page-data'

defineProps<{ outcome: Outcome }>()

// Le signe double la couleur, pour ceux qui ne la distinguent pas.
const tags: Record<Outcome, { sign: string; label: string }> = {
  passed: { sign: '✓', label: 'réussi' },
  failed: { sign: '✗', label: 'échoué' },
  untested: { sign: '?', label: 'non testé' },
  outdated: { sign: '↻', label: 'à relancer' },
}
</script>

<template>
  <span class="outcome" :class="outcome">
    <span class="sign" aria-hidden="true">{{ tags[outcome].sign }}</span>
    {{ tags[outcome].label }}
  </span>
</template>

<style scoped>
.outcome {
  color: light-dark(#965000, #f0a64b);
  font-size: 0.875rem;
  font-weight: 600;
  white-space: nowrap;
}
.outcome.passed {
  color: light-dark(#1a7f45, #5cc98a);
}
.outcome.failed {
  color: var(--alert);
}
.sign {
  margin-right: 0.3em;
}
</style>
