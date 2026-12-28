# Selah's website

The help and guides at [selah.thevalidcreative.com](https://selah.thevalidcreative.com), made with [VitePress](https://vitepress.dev) and hosted on Vercel.

```bash
pnpm install
pnpm dev      # look at it while you write
pnpm build    # make the site
pnpm check    # after a build: every link, heading and picture has to exist
```

- Articles are Markdown files in `content/`. A new one also goes in the menu in `.vitepress/config.mts`.
- Describe only what the app really does, in the words the app uses.
- Screenshots are in `content/public/screens/`, with their sizes in `.vitepress/screens.json`.
- When a new version of Selah is released, go through `content/known-issues.md` and the version in the footer.
