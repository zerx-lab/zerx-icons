import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";
import { liveConfig } from "../../packages/ui-core/vite.ts";

export default defineConfig(({ command }) => ({ ...liveConfig("src/live.svelte.ts", command), plugins: [svelte()] }));
