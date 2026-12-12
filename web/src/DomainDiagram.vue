<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import { layoutDomains } from './domain-layout'
import { isChanged, type PageDomain, type PageFlow } from './page-data'
import StatusTag from './StatusTag.vue'

const props = defineProps<{ domains: PageDomain[]; flows: PageFlow[] }>()
defineEmits<{ select: [id: string] }>()

const { width, height, boxes, arrows } = layoutDomains(props.domains, props.flows)

// Le schéma se réduit un peu pour tenir. En dessous, il devient une liste sur un petit écran,
// et défile s'il est simplement très large.
const SMALLEST_SCALE = 0.8
const SMALL_SCREEN = 600
const frame = ref<HTMLElement>()
const scale = ref(1)
const compact = ref(false)
const observer = window.ResizeObserver && new ResizeObserver(fit)

function fit() {
  // 8 : les marges intérieures du cadre.
  const available = (frame.value?.clientWidth ?? Infinity) - 8
  compact.value = available < Math.min(width * SMALLEST_SCALE, SMALL_SCREEN)
  scale.value = compact.value ? 1 : Math.min(1, Math.max(SMALLEST_SCALE, available / width))
}
onMounted(() => observer?.observe(frame.value!))
onUnmounted(() => observer?.disconnect())

const names = new Map(props.domains.map((domain) => [domain.id, domain.name]))
const px = (rect: { x: number; y: number; width: number; height: number }) => ({
  left: `${rect.x}px`,
  top: `${rect.y}px`,
  width: `${rect.width}px`,
  height: `${rect.height}px`,
})
</script>

<template>
  <section class="diagram" :class="{ compact }" data-diagram>
    <p class="note">
      Responsabilités et flux déclarés dans la carte, pas vérifiés dans le code.
    </p>
    <div ref="frame" class="scroll">
      <div class="canvas" :style="{ '--width': `${width}px`, '--height': `${height}px`, zoom: scale }">
        <svg :viewBox="`0 0 ${width} ${height}`" :width="width" :height="height" aria-hidden="true">
          <template v-for="arrow in arrows" :key="`${arrow.flow.from} ${arrow.flow.to}`">
            <path class="line" :class="arrow.flow.status" :d="arrow.path" data-line />
            <path class="head" :class="arrow.flow.status" :d="arrow.head" />
          </template>
        </svg>
        <button
          v-for="box in boxes"
          :key="box.domain.id"
          type="button"
          class="domain"
          :class="box.domain.status"
          :style="px(box)"
          :data-domain="box.domain.name"
          @click="$emit('select', box.domain.id)"
        >
          <span class="title">
            <span class="name">{{ box.domain.name }}</span>
            <StatusTag :status="box.domain.status" />
          </span>
          <span class="responsibility">{{ box.domain.responsibility ?? 'non décrit' }}</span>
        </button>
        <p
          v-for="{ flow, label } in arrows"
          :key="`${flow.from} ${flow.to}`"
          class="flow"
          :class="flow.status"
          :style="px(label)"
          data-flow
        ><span class="ends">{{ names.get(flow.from) }} envoie à {{ names.get(flow.to) }} : </span><template v-if="flow.former"><del>{{ flow.former }}</del>{{ ' ' }}</template><component
            :is="flow.status === 'deleted' ? 'del' : 'span'"
          >{{ flow.data }}</component><template v-if="isChanged(flow)">{{ ' ' }}<StatusTag
            class="flow-status"
            :status="flow.status!"
          /></template></p>
      </div>
    </div>
  </section>
</template>

<style scoped>
.note {
  margin: 0 0 0.75rem;
  color: var(--soft);
  font-size: 0.875rem;
}
.scroll {
  overflow-x: auto;
  /* Laisse la place au contour des boîtes et à celui du focus. */
  padding: 4px;
}
.canvas {
  position: relative;
  width: var(--width);
  height: var(--height);
  margin: 0 auto;
}
svg {
  position: absolute;
  inset: 0;
}
.line {
  fill: none;
  stroke: var(--status, var(--soft));
  stroke-width: 1.25;
}
.line.added,
.line.modified {
  stroke-width: 2;
}
.line.deleted {
  stroke-dasharray: 5 4;
}
.head {
  fill: var(--status, var(--soft));
}
.domain {
  all: unset;
  position: absolute;
  box-sizing: border-box;
  padding: 0.6rem 0.75rem;
  background: var(--surface);
  border: 1px solid var(--status, var(--line));
  border-radius: 8px;
  cursor: pointer;
}
.domain:hover {
  background: var(--hover);
}
.domain:focus-visible {
  outline: 2px solid currentColor;
  outline-offset: 2px;
}
.domain.deleted {
  border-style: dashed;
}
.title {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 0 0.5rem;
}
.name {
  font-weight: 600;
  overflow-wrap: anywhere;
}
.responsibility {
  display: block;
  color: var(--soft);
  font-size: 0.875rem;
  line-height: 20px;
}
.flow {
  position: absolute;
  display: grid;
  place-content: center;
  margin: 0;
  font-size: 0.8125rem;
  line-height: 18px;
  text-align: center;
}
del {
  color: var(--soft);
}
.flow-status {
  margin: 0;
  font-size: inherit;
}
/* Lu par les lecteurs d'écran ; à l'écran, la flèche le dit déjà. */
.ends {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
}
/* Sur un petit écran, les flèches laissent la place à deux listes : les domaines, puis les flux. */
.compact svg {
  display: none;
}
.compact .canvas {
  display: grid;
  gap: 0.5rem;
  width: auto;
  height: auto;
}
.compact .domain,
.compact .flow {
  position: static;
  width: auto !important;
  height: auto !important;
}
.compact .flow {
  display: block;
  text-align: left;
}
.compact .ends {
  position: static;
  width: auto;
  height: auto;
  clip-path: none;
  white-space: normal;
  color: var(--soft);
}
</style>
