import { defineConfig, type DefaultTheme } from "vitepress";
import screens from "./screens.json";

const SITE = "https://selah.thevalidcreative.com";
const REPO = "https://github.com/thevalidcreative/selah";
const DESCRIPTION =
  "Guides, settings, troubleshooting and answers for Selah, the free app that puts songs, Bible verses and media on the screen at church.";

const page = (text: string, link: string): DefaultTheme.SidebarItem => ({
  text,
  link,
});

const sidebar: DefaultTheme.SidebarItem[] = [
  {
    text: "Getting started",
    items: [
      page("What Selah is", "/getting-started/what-is-selah"),
      page("Install Selah", "/getting-started/install"),
      page("Set up in three choices", "/getting-started/first-setup"),
      page("Run your first service", "/getting-started/first-service"),
    ],
  },
  {
    text: "Platform overview",
    items: [
      page("Around the app", "/overview/around-the-app"),
      page("How it works together", "/overview/how-it-works"),
      page("Privacy and the internet", "/overview/privacy"),
      page("Words used in Selah", "/overview/words-used"),
    ],
  },
  {
    text: "User guides",
    items: [
      page("Plan a service", "/guides/plan-a-service"),
      page("Run the service live", "/guides/run-live"),
      page("Add and edit songs", "/guides/songs"),
      page("Bring in song files", "/guides/import-songs"),
      page("Show Bible verses", "/guides/show-verses"),
      page("Add a Bible translation", "/guides/add-a-translation"),
      page("Let Selah listen for verses", "/guides/listening"),
      page("Pictures, video and sound", "/guides/media"),
      page("PowerPoint and PDF slides", "/guides/powerpoint-pdf"),
      page("Countdowns and announcements", "/guides/countdowns-announcements"),
      page("Messages and the speaker's clock", "/guides/messages-and-clock"),
      page("Choose how the screen looks", "/guides/look-and-themes"),
      page("Use more than one screen", "/guides/several-screens"),
      page("Phones and tablets", "/guides/phones-and-tablets"),
      page("OBS, vMix and streaming", "/guides/obs-vmix"),
      page("Stream Deck and MIDI pedals", "/guides/stream-deck-midi"),
      page("Show two languages", "/guides/two-languages"),
      page("Share with other computers", "/guides/several-computers"),
      page("Back up and restore", "/guides/backup"),
    ],
  },
  {
    text: "Features",
    items: [
      page("All features and uses", "/features/"),
      page("Search box", "/features/search"),
      page("Verse detection", "/features/verse-detection"),
      page("Keyboard shortcuts", "/features/keyboard"),
      page("Files and limits", "/features/files-and-limits"),
    ],
  },
  {
    text: "Account and settings",
    items: [
      page("Accounts and access", "/settings/accounts"),
      page("How settings work", "/settings/"),
      page("Basics", "/settings/basics"),
      page("Microphone", "/settings/microphone"),
      page("Listening", "/settings/listening"),
      page("Screen", "/settings/screen"),
      page("Media", "/settings/media"),
      page("Bible text", "/settings/bible-text"),
      page("Backup and sharing", "/settings/backup-and-sharing"),
      page("Where Selah keeps its files", "/settings/data-folder"),
    ],
  },
  {
    text: "Best practices",
    items: [
      page("Before the service", "/best-practices/before-the-service"),
      page("Words people can read", "/best-practices/readable-screens"),
      page("Sound for listening", "/best-practices/sound-for-listening"),
      page("Train volunteers", "/best-practices/volunteers"),
      page("Keep your library safe", "/best-practices/safe-library"),
    ],
  },
  {
    text: "Help",
    items: [
      page("Frequently asked questions", "/faq"),
      page("Troubleshooting", "/troubleshooting/"),
      page("Installing and opening", "/troubleshooting/install"),
      page("The screen", "/troubleshooting/screen"),
      page("Listening and microphone", "/troubleshooting/listening"),
      page("Media and slides", "/troubleshooting/media-and-slides"),
      page("Songs and Bibles", "/troubleshooting/songs-and-bibles"),
      page("Phones, OBS and buttons", "/troubleshooting/devices"),
      page("Sharing and backup", "/troubleshooting/sharing-and-backup"),
      page("Known issues", "/known-issues"),
      page("Get help", "/support"),
    ],
  },
];

export default defineConfig({
  title: "Selah",
  titleTemplate: ":title | Selah Help",
  description: DESCRIPTION,
  lang: "en-GB",
  srcDir: "content",
  cleanUrls: true,
  lastUpdated: false,
  appearance: "dark",
  sitemap: { hostname: SITE },
  head: [
    ["link", { rel: "icon", type: "image/svg+xml", href: "/icon.svg" }],
    ["link", { rel: "apple-touch-icon", href: "/icon.png" }],
    [
      "link",
      {
        rel: "preload",
        href: "/fonts/CreatoDisplay-Regular.woff",
        as: "font",
        type: "font/woff",
        crossorigin: "",
      },
    ],
    ["meta", { name: "theme-color", content: "#0a0e19" }],
    ["meta", { property: "og:site_name", content: "Selah" }],
    ["meta", { property: "og:type", content: "website" }],
    ["meta", { property: "og:image", content: `${SITE}/share.png` }],
    ["meta", { property: "og:image:width", content: "1200" }],
    ["meta", { property: "og:image:height", content: "630" }],
    ["meta", { name: "twitter:card", content: "summary_large_image" }],
  ],
  transformPageData(data) {
    const path = data.relativePath
      .replace(/(^|\/)index\.md$/, "$1")
      .replace(/\.md$/, "");
    const url = `${SITE}/${path}`;
    data.frontmatter.head ??= [];
    data.frontmatter.head.push(
      ["link", { rel: "canonical", href: url }],
      ["meta", { property: "og:url", content: url }],
      ["meta", { property: "og:title", content: data.title || "Selah" }],
      [
        "meta",
        {
          property: "og:description",
          content: data.description || DESCRIPTION,
        },
      ],
    );
  },
  markdown: {
    config(md) {
      // Screenshots keep their place while loading and open in full on a click.
      md.renderer.rules.image = (tokens, index) => {
        const token = tokens[index];
        const src = token.attrGet("src") ?? "";
        const size = (screens as Record<string, number[]>)[src];
        if (!size) {
          throw new Error(`There is no screenshot ${src}`);
        }
        const [width, height] = size;
        const alt = md.utils.escapeHtml(token.content);
        const small = width <= 1300 ? ' class="shot shot-small"' : ' class="shot"';
        return `<a${small} href="${src}" target="_blank" rel="noopener" title="Open the full picture"><img src="${src}" alt="${alt}" width="${width}" height="${height}" loading="lazy" decoding="async"></a>`;
      };
    },
  },
  themeConfig: {
    logo: { src: "/icon.svg", alt: "" },
    siteTitle: "Selah",
    nav: [
      { text: "Get started", link: "/getting-started/what-is-selah" },
      {
        text: "Guides",
        link: "/guides/plan-a-service",
        activeMatch: "^/guides/",
      },
      { text: "Settings", link: "/settings/", activeMatch: "^/settings/" },
      {
        text: "Troubleshooting",
        link: "/troubleshooting/",
        activeMatch: "^/troubleshooting/",
      },
      { text: "Download", link: "/getting-started/install" },
    ],
    sidebar,
    outline: { level: [2, 3], label: "On this page" },
    docFooter: { prev: "Previous", next: "Next" },
    darkModeSwitchLabel: "Look",
    sidebarMenuLabel: "All articles",
    returnToTopLabel: "Back to top",
    externalLinkIcon: true,
    notFound: {
      title: "This page is not here",
      quote:
        "It may have moved. Search for what you need, or start again from the home page.",
      linkLabel: "Go to the home page",
      linkText: "Go to the home page",
    },
    socialLinks: [{ icon: "github", link: REPO, ariaLabel: "Selah on GitHub" }],
    footer: {
      message: `Selah is free and open source under the <a href="${REPO}/blob/main/LICENSE">Apache 2.0 licence</a>. These pages describe Selah 0.4.1.`,
    },
    search: {
      provider: "local",
      options: {
        translations: {
          button: { buttonText: "Search", buttonAriaLabel: "Search the help" },
          modal: {
            noResultsText: "Nothing found for",
            resetButtonTitle: "Clear the search",
          },
        },
        miniSearch: {
          searchOptions: {
            fuzzy: 0.2,
            prefix: true,
            boost: { title: 6, titles: 2, text: 1 },
          },
        },
      },
    },
  },
});
