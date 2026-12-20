<script setup lang="ts">
import { useData } from "vitepress";

const { theme } = useData();
const english = ["Found a bug, or something here is wrong or unclear?", "Open an issue on GitHub", ". It takes a minute and helps a lot."];
</script>

<template>
  <p v-if="theme.issues" class="report-issue">
    {{ (theme.reportIssueText ?? english)[0] }}
    <a :href="theme.issues">{{ (theme.reportIssueText ?? english)[1] }}</a>{{ (theme.reportIssueText ?? english)[2] }}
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
