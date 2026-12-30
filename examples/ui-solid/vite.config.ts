import { defineConfig } from "vite";
import solid from "vite-plugin-solid";
import { liveConfig } from "../../packages/ui-core/vite.ts";

export default defineConfig(({ command }) => ({ ...liveConfig("src/live.tsx", command), plugins: [solid()] }));
