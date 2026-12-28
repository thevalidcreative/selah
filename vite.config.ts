import { cpSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { defineConfig, type Plugin } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

// Tauri expects a fixed dev server port unless started with --strictPort.
const host = process.env.TAURI_DEV_HOST;

/** Resolves a path relative to this config file (ESM-safe, no `__dirname`). */
const resolvePath = (relative: string) =>
  fileURLToPath(new URL(relative, import.meta.url));

/**
 * Files the PDF reader opens by name while it runs: fonts, character maps and
 * image decoders. `lib/deck.ts` looks for them here, and in `node_modules`
 * during development.
 */
const pdfFiles: Plugin = {
  name: "selah-pdf-files",
  apply: "build",
  closeBundle() {
    for (const folder of ["cmaps", "standard_fonts", "wasm"]) {
      cpSync(
        resolvePath(`./node_modules/pdfjs-dist/${folder}`),
        resolvePath(`./dist/pdfjs/${folder}`),
        { recursive: true },
      );
    }
  },
};

// https://vite.dev/config/
export default defineConfig({
  plugins: [react(), tailwindcss(), pdfFiles],

  resolve: {
    alias: {
      "@": resolvePath("./src"),
    },
  },

  // Vite options tailored for Tauri development.
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // Ignore Rust source changes while polishing the frontend.
      ignored: ["**/src-tauri/**"],
    },
  },

  // Multi-page build: the operator app + the dedicated presentation window.
  // The presentation window loads `presentation.html` from its own webview so
  // it never needs routing logic shared with the operator UI.
  build: {
    rollupOptions: {
      input: {
        main: resolvePath("./index.html"),
        presentation: resolvePath("./presentation.html"),
        // The stage view, and everything opened in a browser.
        web: resolvePath("./web.html"),
      },
    },
    target: "es2021",
    minify: process.env.TAURI_ENV_DEBUG ? false : "esbuild",
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
  },
});
