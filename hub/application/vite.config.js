// The hub's scripts — the profile's map (0079, 2) and the picker (0075) —
// built into public/build, never committed: the image builds them (npm run build).
import { defineConfig } from "vite";
import { svelte, vitePreprocess } from "@sveltejs/vite-plugin-svelte";

export default defineConfig({
  plugins: [svelte({ preprocess: vitePreprocess() })],
  publicDir: false,
  build: {
    outDir: "public/build",
    emptyOutDir: true,
    rollupOptions: {
      input: { "profile-map": "assets/map/main.ts", pick: "assets/pick/main.ts" },
      output: { entryFileNames: "[name].js", chunkFileNames: "chunk-[hash].js", assetFileNames: "[name].[ext]" },
    },
  },
});
