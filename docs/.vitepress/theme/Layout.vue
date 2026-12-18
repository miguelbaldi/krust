<script setup lang="ts">
import DefaultTheme from 'vitepress/theme'
import { useData } from 'vitepress'

const { site } = useData()
</script>

<template>
  <DefaultTheme.Layout />
</template>
