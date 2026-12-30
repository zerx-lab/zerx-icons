import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { liveConfig } from "../../packages/ui-core/vite.ts";

export default defineConfig(({ command }) => ({ ...liveConfig("src/live.tsx", command), plugins: [react()] }));
