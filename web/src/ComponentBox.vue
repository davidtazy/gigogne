<script setup lang="ts">
import FileList from './FileList.vue'
import MapBox from './MapBox.vue'
import PathList from './PathList.vue'
import ProtectionList from './ProtectionList.vue'
import { changedFiles, count, type PageComponent } from './page-data'

const props = defineProps<{ component: PageComponent }>()

const changed = changedFiles(props.component.files).length
const files = props.component.status === 'planned_new'
  ? 'à créer'
  : changed
  ? `${count(changed, 'fichier')} ${changed > 1 ? 'changés' : 'changé'}`
  : count(props.component.file_count, 'fichier')
const detail = props.component.paths ? `${files}, frontière changée` : files
</script>

<template>
  <MapBox
    :name="component.name"
    :status="component.status"
    :detail="detail"
    :openable="changed > 0"
  >
    <template v-if="component.paths || component.protection" #always>
      <PathList v-if="component.paths" :paths="component.paths" />
      <ProtectionList v-if="component.protection" :scenarios="component.protection" />
    </template>
    <FileList :files="component.files" />
  </MapBox>
</template>
