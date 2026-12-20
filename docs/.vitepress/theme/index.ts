// Default VitePress theme, recoloured to match the landing page,
// with a link back to it above the sidebar and a bug-report line under every page.
import { h } from "vue";
import DefaultTheme from "vitepress/theme";
import BackHome from "./BackHome.vue";
import ReportIssue from "./ReportIssue.vue";
import "./colors.css";

export default {
  extends: DefaultTheme,
  Layout: () => h(DefaultTheme.Layout, null, {
      "sidebar-nav-before": () => h(BackHome),
      "doc-after": () => h(ReportIssue),
    }),
};
