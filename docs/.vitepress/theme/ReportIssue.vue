<script setup lang="ts">
import { useData } from "vitepress";

const { theme } = useData();
</script>

<template>
  <p v-if="theme.issues" class="report-issue">
    Found a bug, or something here is wrong or unclear?
    <a :href="theme.issues">Open an issue on GitHub</a>. It takes a minute and helps a lot.
  </p>
</template>

<style scoped>
.report-issue {
  margin-top: 48px;
  padding-top: 16px;
  border-top: 1px solid var(--vp-c-divider);
  font-size: 14px;
  color: var(--vp-c-text-2);
}
.report-issue a {
  color: var(--vp-c-text-1);
  text-decoration: underline;
}
</style>
