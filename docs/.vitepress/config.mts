import { defineConfig } from "vitepress";

// Set by the GitHub Pages workflow (.github/workflows/pages.yml).
// Empty locally: docs live at the root, with no external links.
const DOCS_BASE = process.env.DOCS_BASE ?? "/";
const SITE_URL = process.env.SITE_URL; // landing page (web/index.html), absolute URL
/** Landing page path without SITE_URL: the parent folder of the docs. */
const SITE_ROOT = SITE_URL ?? DOCS_BASE.replace(/docs\/$/, "");
// defaults to "config.repo" in package.json; the Pages workflow passes the real URL
const REPO_URL = process.env.REPO_URL ?? process.env.npm_package_config_repo;
const DESCRIPTION = "A screenshot tool for macOS and Linux: freeze, select, annotate, copy or save.";
/** English-only pages (developer docs); every other page has a copy under vi/. */
const UNTRANSLATED = ["technical.md"];
const DOWNLOAD = REPO_URL ? [{ text: "Download", link: `${REPO_URL}/releases` }] : [];
const HOME = SITE_URL ? [{ text: "Home", link: SITE_URL, target: "_self" }] : [];

export default defineConfig({
  title: "Snapit",
  description: DESCRIPTION,
  lang: "en-US",
  head: [
    // the landing page's icon; served at the site root (missing only in plain docs:dev)
    ["link", { rel: "icon", href: `${SITE_ROOT}favicon.svg`, type: "image/svg+xml" }],
    ["link", { rel: "apple-touch-icon", href: `${SITE_ROOT}apple-touch-icon.png` }],
    // GitHub's own feed of releases: one entry per version
    ["link", { rel: "alternate", type: "application/atom+xml", title: "Snapit releases", href: `${REPO_URL}/releases.atom` }],
    ["link", { rel: "stylesheet", href: "https://fonts.googleapis.com/css2?family=Geist:wght@400..700&family=Geist+Mono:wght@400..500&display=swap" }],
  ],
  // Moved to the site root by site:build, with the landing page added, so one sitemap covers the site.
  ...(SITE_URL && {
    sitemap: {
      hostname: `${SITE_URL}docs/`,
      // vi/technical only points to the English page: keep it out, and no language alternates for it
      transformItems: (items) => [
        { url: SITE_URL },
        ...items
          .filter((item) => !item.url.startsWith("vi/technical"))
          .map((item) => (item.url.startsWith("technical") ? { ...item, links: undefined } : item)),
      ],
    },
  }),
  // Canonical URL, language alternates and share tags for every page.
  transformHead: ({ pageData }) => {
    if (!SITE_URL) return [];
    const pageUrl = (path: string) => `${SITE_URL}docs/${path.replace(/index\.md$/, "").replace(/\.md$/, ".html")}`;
    const url = pageUrl(pageData.relativePath);
    const english = pageData.relativePath.replace(/^vi\//, "");
    const title = pageData.title?.includes("Snapit") ? pageData.title : `${pageData.title} | Snapit`;
    const description = pageData.description || DESCRIPTION;
    const alternates: [string, Record<string, string>][] = UNTRANSLATED.includes(english)
      ? []
      : [
          ["link", { rel: "alternate", hreflang: "en", href: pageUrl(english) }],
          ["link", { rel: "alternate", hreflang: "vi", href: pageUrl(`vi/${english}`) }],
          ["link", { rel: "alternate", hreflang: "x-default", href: pageUrl(english) }],
        ];
    return [
      ["link", { rel: "canonical", href: url }],
      ...alternates,
      ["meta", { property: "og:locale", content: english === pageData.relativePath ? "en_US" : "vi_VN" }],
      ["meta", { property: "og:type", content: "article" }],
      ["meta", { property: "og:site_name", content: "Snapit" }],
      ["meta", { property: "og:title", content: title }],
      ["meta", { property: "og:description", content: description }],
      ["meta", { property: "og:url", content: url }],
      ["meta", { property: "og:image", content: `${SITE_URL}share.jpg` }],
      ["meta", { name: "twitter:card", content: "summary_large_image" }],
    ];
  },
  base: DOCS_BASE,
  // "Last updated" on each page and <lastmod> in the sitemap (the Pages workflow fetches full history)
  lastUpdated: true,

  locales: {
    root: { label: "English", lang: "en-US" },
    vi: {
      label: "Tiếng Việt",
      lang: "vi-VN",
      title: "Snapit",
      description: "App chụp màn hình miễn phí cho Mac và Linux: bấm phím, khoanh vùng, vẽ, copy hoặc lưu.",
      themeConfig: {
        backHomeText: "← Về trang chủ Snapit",
        reportIssueText: ["Thấy lỗi, hay chỗ nào viết sai, khó hiểu?", "Mở issue trên GitHub", " nhé, mất có một phút mà giúp ích nhiều lắm."],
        nav: [
          ...HOME.map((item) => ({ ...item, text: "Trang chủ" })),
          { text: "Cài đặt", link: "/vi/install" },
          { text: "Cách dùng", link: "/vi/usage" },
          ...DOWNLOAD.map((item) => ({ ...item, text: "Tải về" })),
        ],
        sidebar: [
          {
            text: "Dùng Snapit",
            items: [
              { text: "Cài đặt", link: "/vi/install" },
              { text: "Cách dùng", link: "/vi/usage" },
              { text: "Sửa lỗi", link: "/vi/troubleshooting" },
            ],
          },
          {
            text: "Tìm hiểu thêm",
            items: [
              { text: "Có gì mới", link: "/vi/changelog" },
              { text: "Quyền riêng tư", link: "/vi/privacy" },
              { text: "Snapit làm gì trên máy bạn", link: "/vi/your-computer" },
              { text: "Bảo mật", link: "/vi/security" },
            ],
          },
          {
            text: "Cho lập trình viên",
            items: [{ text: "Technical notes (tiếng Anh)", link: "/technical" }],
          },
        ],
        footer: {
          message: "Phát hành theo giấy phép MIT.",
          copyright: "© 2026 ngtrthvu",
        },
        outline: { level: [2, 3], label: "Trong trang này" },
        docFooter: { prev: "Trang trước", next: "Trang sau" },
        lastUpdated: { text: "Cập nhật lần cuối" },
        darkModeSwitchLabel: "Giao diện",
        lightModeSwitchTitle: "Chuyển sang nền sáng",
        darkModeSwitchTitle: "Chuyển sang nền tối",
        sidebarMenuLabel: "Mục lục",
        returnToTopLabel: "Lên đầu trang",
        langMenuLabel: "Đổi ngôn ngữ",
        skipToContentLabel: "Bỏ qua, tới nội dung",
        notFound: {
          title: "Không tìm thấy trang",
          quote: "Trang này không có hoặc đã bị dời đi chỗ khác.",
          linkLabel: "Về trang hướng dẫn",
          linkText: "Về trang hướng dẫn",
        },
      },
    },
  },

  themeConfig: {
    // read by theme/BackHome.vue: the "Back to Snapit home" link above the sidebar
    home: SITE_ROOT,
    // "Snapit" at the top left goes back to the landing page
    logoLink: { link: SITE_ROOT, target: "_self" },
    // nav takes external links only as absolute URLs; relative paths get the docs base prepended.
    // Download: not /releases/latest, GitHub leaves pre-releases (betas) out of "latest".
    nav: [...HOME, { text: "Install", link: "/install" }, { text: "How to use", link: "/usage" }, ...DOWNLOAD],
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
    search: {
      provider: "local",
      options: {
        locales: {
          vi: {
            translations: {
              button: { buttonText: "Tìm kiếm", buttonAriaLabel: "Tìm kiếm" },
              modal: {
                displayDetails: "Hiện chi tiết",
                resetButtonTitle: "Xoá ô tìm kiếm",
                backButtonTitle: "Đóng",
                noResultsText: "Không tìm thấy kết quả cho",
                footer: { selectText: "để chọn", navigateText: "để di chuyển", closeText: "để đóng" },
              },
            },
          },
        },
      },
    },
    outline: { level: [2, 3] },
  },
});
