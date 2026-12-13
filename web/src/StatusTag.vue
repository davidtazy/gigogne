<script setup lang="ts">
import type { Status } from './page-data'

defineProps<{ status: Status }>()

// Le signe double la couleur, pour ceux qui ne la distinguent pas.
const tags: Record<Status, { sign: string; label: string }> = {
  added: { sign: '+', label: 'ajouté' },
  modified: { sign: '~', label: 'modifié' },
  deleted: { sign: '−', label: 'supprimé' },
  unchanged: { sign: '', label: 'inchangé' },
  planned: { sign: '◦', label: 'prévu' },
  planned_new: { sign: '+', label: 'nouveau' },
}
</script>

<template>
  <span class="tag" :class="status">
    <span v-if="tags[status].sign" class="sign" aria-hidden="true">{{ tags[status].sign }}</span>
    {{ tags[status].label }}
  </span>
</template>

<style scoped>
.tag {
  margin-left: auto;
  color: var(--status, var(--soft));
  font-size: 0.875rem;
  font-weight: 600;
  white-space: nowrap;
}
.sign {
  margin-right: 0.3em;
}
.tag.unchanged {
  font-weight: 400;
}
</style>
