import { resolve } from "node:path";
import { defineConfig } from "vite";
import { svelte, vitePreprocess } from "@sveltejs/vite-plugin-svelte";

const repoRoot = import.meta.dirname;

export default defineConfig({
  root: resolve(repoRoot, "crates/sin-server"),
  base: "/build/",
  publicDir: false,
  plugins: [
    svelte({
      configFile: false,
      preprocess: vitePreprocess(),
    }),
  ],
  resolve: {
    conditions: ["svelte", "browser"],
    alias: {
      "@": resolve(repoRoot, "crates/sin-server/resources/js"),
    },
  },
  optimizeDeps: {
    exclude: ["maplibre-gl"],
  },
  worker: {
    format: "es",
  },
  build: {
    outDir: resolve(repoRoot, "crates/sin-server/public/build"),
    emptyOutDir: true,
    manifest: true,
    rollupOptions: {
      input: resolve(repoRoot, "crates/sin-server/resources/js/app.ts"),
    },
  },
});
