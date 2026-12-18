import { defineConfig } from "vitepress";

// https://vitepress.dev/reference/site-config
export default defineConfig({
  title: "KRust",
  description: "A Kafka desktop client built with Rust and libcosmic.",
  base: process.env.DOCS_BASE ?? "/",
  //base: '/krust/',
  cleanUrls: true,
  lastUpdated: true,
  lastUpdatedText: "Last updated",
  themeConfig: {
    nav: [
      { text: "Home", link: "/" },
      { text: "Getting Started", link: "/getting-started/" },
      { text: "Installation", link: "/installation/" },
      { text: "Features", link: "/features/" },
      { text: "API Documentation", link: "/api-documentation/" },
      { text: "Troubleshooting", link: "/troubleshooting/" },
      { text: "Contributing", link: "/contributing/" },
    ],
    sidebar: {
      "/": [
        {
          text: "Getting Started",
          items: [
            { text: "Home", link: "/" },
            { text: "Getting Started", link: "/getting-started/" },
            { text: "Installation", link: "/installation/" },
          ],
        },
        {
          text: "Features",
          items: [
            { text: "Features Overview", link: "/features/" },
            { text: "API Documentation", link: "/api-documentation/" },
          ],
        },
        {
          text: "Support",
          items: [
            { text: "Troubleshooting", link: "/troubleshooting/" },
            { text: "Contributing", link: "/contributing/" },
          ],
        },
      ],
    },
    search: {
      provider: "local",
    },
    socialLinks: [{ icon: "github", link: "https://github.com/miguelbaldi/krust" }],
  },
});
