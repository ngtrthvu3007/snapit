<script setup lang="ts">
import { useData } from "vitepress";

const { theme } = useData();
</script>

<template>
  <a class="back-home" :href="theme.home" target="_self">{{
    theme.backHomeText ?? "← Back to Snapit home"
  }}</a>
</template>

<style scoped>
.back-home {
  display: flex;
  align-items: center;
  min-height: 44px;
  margin-top: 16px;
  font-size: 14px;
  font-weight: 500;
  color: var(--vp-c-text-1);
  border-bottom: 1px solid var(--vp-c-divider);
  transition: color 0.2s;
}
.back-home:hover {
  color: var(--vp-c-text-2);
}
</style>
