import { defineConfig } from "vitepress";

// https://vitepress.dev/reference/site-config
export default defineConfig({
  title: "KRust",
  description: "A Kafka desktop client built with Rust and libcosmic.",
  root: "./",
  cleanUrls: true,
  titleTemplate: "{name} – {title}",
  lastUpdated: "last updated",
  lastUpdatedPosition: "right",
  social: {
    github: "https://github.com/miguelbaldi/krust",
  },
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
  },
});
