import { defineConfig } from "vitepress";

// Set by the GitHub Pages workflow (.github/workflows/pages.yml).
// Empty locally: docs live at the root, with no external links.
const DOCS_BASE = process.env.DOCS_BASE ?? "/";
const SITE_URL = process.env.SITE_URL; // landing page (web/index.html), absolute URL
/** Landing page path without SITE_URL: the parent folder of the docs. */
const SITE_ROOT = SITE_URL ?? DOCS_BASE.replace(/docs\/$/, "");
// defaults to "config.repo" in package.json; the Pages workflow passes the real URL
const REPO_URL = process.env.REPO_URL ?? process.env.npm_package_config_repo;

export default defineConfig({
  title: "Snapit",
  description: "A screenshot tool for macOS and Linux: freeze, select, annotate, copy or save.",
  lang: "en-US",
  head: [["link", { rel: "stylesheet", href: "https://fonts.googleapis.com/css2?family=Geist:wght@400..700&family=Geist+Mono:wght@400..500&display=swap" }]],
  base: DOCS_BASE,

  themeConfig: {
    // read by theme/BackHome.vue: the "Back to Snapit home" link above the sidebar
    home: SITE_ROOT,
    // "Snapit" at the top left goes back to the landing page
    logoLink: { link: SITE_ROOT, target: "_self" },
    nav: [
      // nav takes external links only as absolute URLs; relative paths get the docs base prepended
      ...(SITE_URL ? [{ text: "Home", link: SITE_URL, target: "_self" }] : []),
      { text: "Install", link: "/install" },
      { text: "How to use", link: "/usage" },
      // not /releases/latest: GitHub leaves pre-releases (betas) out of "latest"
      ...(REPO_URL ? [{ text: "Download", link: `${REPO_URL}/releases` }] : []),
    ],
    sidebar: [
      {
        text: "Using the app",
        items: [
          { text: "Install", link: "/install" },
          { text: "How to use", link: "/usage" },
          { text: "Troubleshooting", link: "/troubleshooting" },
        ],
      },
      {
        text: "About",
        items: [
          { text: "Changelog", link: "/changelog" },
          { text: "Privacy", link: "/privacy" },
          { text: "What Snapit does on your computer", link: "/your-computer" },
          { text: "Security", link: "/security" },
        ],
      },
      {
        text: "Working on the code",
        items: [{ text: "Technical notes", link: "/technical" }],
      },
    ],
    socialLinks: REPO_URL ? [{ icon: "github", link: REPO_URL }] : [],
    issues: REPO_URL ? `${REPO_URL}/issues/new/choose` : undefined,
    footer: {
      message: "Released under the MIT Licence.",
      copyright: "© 2026 ngtrthvu",
    },
    search: { provider: "local" },
    outline: { level: [2, 3] },
  },
});
