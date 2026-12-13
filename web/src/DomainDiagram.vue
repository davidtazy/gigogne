<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, shallowRef } from 'vue'
import { layoutDomains, type Heights } from './domain-layout'
import { isChanged, type PageDomain, type PageFlow } from './page-data'
import StatusTag from './StatusTag.vue'

const props = defineProps<{ domains: PageDomain[]; flows: PageFlow[] }>()
defineEmits<{ select: [id: string] }>()

const layout = shallowRef(layoutDomains(props.domains, props.flows))

// Le schéma se réduit un peu pour tenir, puis défile. Sur un petit écran, il se montre d'abord en
// entier, même si les textes sont petits ; le lecteur l'agrandit pour les lire.
const SMALLEST_SCALE = 0.8
const SMALL_SCREEN = 600
const frame = ref<HTMLElement>()
const available = ref(Infinity)
const enlarged = ref(false)
const observer = window.ResizeObserver && new ResizeObserver(measure)

const small = computed(() => available.value < Math.min(layout.value.width * SMALLEST_SCALE, SMALL_SCREEN))
const scale = computed(() => {
  const { width } = layout.value
  if (small.value) return enlarged.value ? 1 : available.value / width
  return Math.min(1, Math.max(SMALLEST_SCALE, available.value / width))
})

function measure() {
  // 8 : les marges intérieures du cadre.
  const now = (frame.value?.clientWidth ?? Infinity) - 8
  if (now === available.value) return
  available.value = now
  layout.value = layoutDomains(props.domains, props.flows, textHeights())
}
/** La hauteur réelle de chaque texte : un téléphone peut les afficher plus grands que prévu. */
function textHeights(): Heights {
  const items = [...frame.value!.querySelectorAll<HTMLElement>('[data-domain], [data-flow]')]
  const shown = [...layout.value.boxes.map((box) => box.domain), ...layout.value.arrows.map((arrow) => arrow.flow)]
  return new Map(
    items.map((item, i) => {
      const { height } = item.style
      item.style.height = 'auto'
      const needed = item.offsetHeight
      item.style.height = height
      return [shown[i]!, needed]
    }),
  )
}
/** Agrandit autour du milieu du schéma, ou revient à la vue d'ensemble. */
async function toggle() {
  enlarged.value = !enlarged.value
  await nextTick()
  const view = frame.value!
  view.scrollLeft = (view.scrollWidth - view.clientWidth) / 2
}onMounted(() => observer?.observe(frame.value!))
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
  <section class="diagram" data-diagram>
    <p class="note">
      Responsabilités et flux déclarés dans la carte, pas vérifiés dans le code.
    </p>
    <button v-if="small" type="button" class="enlarge" data-enlarge @click="toggle">{{ enlarged ? 'Voir en entier' : 'Agrandir' }}</button>
    <div ref="frame" class="scroll">
      <div class="sized" :style="{ width: `${layout.width * scale}px`, height: `${layout.height * scale}px` }">
        <div class="canvas" :style="{ '--width': `${layout.width}px`, '--height': `${layout.height}px`, transform: `scale(${scale})` }">
          <svg :viewBox="`0 0 ${layout.width} ${layout.height}`" :width="layout.width" :height="layout.height" aria-hidden="true">
            <template v-for="arrow in layout.arrows" :key="`${arrow.flow.from} ${arrow.flow.to}`">
              <path class="line" :class="arrow.flow.status" :d="arrow.path" data-line />
              <path class="head" :class="arrow.flow.status" :d="arrow.head" />
            </template>
          </svg>
          <button
            v-for="box in layout.boxes"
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
            v-for="{ flow, label } in layout.arrows"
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
  transform-origin: 0 0;
}
/* Occupe la place du schéma une fois réduit. */
.sized {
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
  overflow-wrap: anywhere;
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
.enlarge {
  margin-bottom: 0.5rem;
  padding: 0.4rem 0.9rem;
  border: 1px solid var(--line);
  border-radius: 999px;
  background: var(--surface);
  color: var(--text);
  font: inherit;
  cursor: pointer;
}</style>
