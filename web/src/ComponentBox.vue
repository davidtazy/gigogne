<script setup lang="ts">
import FileList from './FileList.vue'
import MapBox from './MapBox.vue'
import { changedFiles, count, type PageComponent } from './page-data'

const props = defineProps<{ component: PageComponent }>()

const changed = changedFiles(props.component.files).length
const detail = changed
  ? `${count(changed, 'fichier')} ${changed > 1 ? 'changés' : 'changé'}`
  : count(props.component.file_count, 'fichier')
</script>

<template>
  <MapBox
    :name="component.name"
    :status="component.status"
    :detail="detail"
    :openable="changed > 0"
  >
    <FileList :files="component.files" />
  </MapBox>
</template>
