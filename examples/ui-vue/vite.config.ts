import vue from "@vitejs/plugin-vue";
import { defineConfig } from "vite";
import { liveConfig } from "../../packages/ui-core/vite.ts";

export default defineConfig(({ command }) => ({ ...liveConfig("src/live.ts", command), plugins: [vue()] }));
