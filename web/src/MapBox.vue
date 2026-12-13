<script setup lang="ts">
import { ref, useId } from 'vue'
import OutcomeTag from './OutcomeTag.vue'
import type { Outcome, Status } from './page-data'
import StatusTag from './StatusTag.vue'

const props = defineProps<{
  name: string
  /** Identifiant affiché avant le nom. */
  prefix?: string
  status: Status
  /** Ce qu'en disent les tests. */
  outcome?: Outcome
  detail: string
  /** Faux quand il n'y a rien à voir à l'intérieur. */
  openable: boolean
  open?: boolean
}>()

const isOpen = ref(props.openable && props.open)
const contentId = useId()

/** Permet au schéma d'ouvrir la boîte, même si le lecteur l'avait refermée. */
defineExpose({ open: () => (isOpen.value = props.openable) })
</script>

<template>
  <section class="box" :class="status" :data-box="name" :data-status="status">
    <component
      :is="openable ? 'button' : 'div'"
      class="header"
      :type="openable ? 'button' : undefined"
      :aria-expanded="openable ? isOpen : undefined"
      :aria-controls="openable ? contentId : undefined"
      @click="openable && (isOpen = !isOpen)"
    >
      <span v-if="openable" class="chevron" :class="{ turned: isOpen }" aria-hidden="true">›</span>
      <span v-if="prefix" class="prefix">{{ prefix }}</span>
      <span class="name">{{ name }}</span>
      <span v-if="detail" class="detail">{{ detail }}</span>
      <span class="tags">
        <OutcomeTag v-if="outcome" :outcome="outcome" />
        <StatusTag :status="status" />
      </span>
    </component>
    <!-- Ce qui se voit sans ouvrir la boîte. -->
    <slot name="always" />
    <div v-if="isOpen" :id="contentId" class="content"><slot /></div>
  </section>
</template>

<style scoped>
.box {
  background: var(--surface);
  border: 1px solid var(--status, var(--line));
  border-radius: 8px;
}
.box.unchanged {
  background: transparent;
  color: var(--soft);
}
.box.deleted {
  border-style: dashed;
}
.header {
  all: unset;
  box-sizing: border-box;
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 0.25rem 0.6rem;
  width: 100%;
  padding: 0.65rem 0.9rem;
  border-radius: 7px;
}
button.header {
  cursor: pointer;
}
button.header:hover {
  background: var(--hover);
}
button.header:focus-visible {
  outline: 2px solid currentColor;
  outline-offset: 2px;
}
.chevron {
  transition: transform 0.12s;
}
.chevron.turned {
  transform: rotate(90deg);
}
.name {
  font-weight: 600;
  overflow-wrap: anywhere;
}
.prefix {
  color: var(--soft);
  font-size: 0.875rem;
  white-space: nowrap;
}
.detail {
  flex: 1;
  color: var(--soft);
  font-size: 0.875rem;
}
.tags {
  display: flex;
  gap: 1rem;
  margin-left: auto;
}
.content {
  padding: 0.15rem 0.9rem 0.9rem;
}
@media (prefers-reduced-motion: reduce) {
  .chevron {
    transition: none;
  }
}
</style>
