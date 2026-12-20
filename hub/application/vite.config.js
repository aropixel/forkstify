// The hub's one script, the profile's map (0079, 2), built into
// public/build — never committed: the image builds it (npm run build).
import { defineConfig } from "vite";
import { svelte, vitePreprocess } from "@sveltejs/vite-plugin-svelte";

export default defineConfig({
  plugins: [svelte({ preprocess: vitePreprocess() })],
  publicDir: false,
  build: {
    outDir: "public/build",
    emptyOutDir: true,
    rollupOptions: {
      input: "assets/map/main.ts",
      output: { entryFileNames: "profile-map.js", assetFileNames: "profile-map.[ext]" },
    },
  },
});
