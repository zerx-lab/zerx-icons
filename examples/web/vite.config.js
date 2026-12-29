import { svelte } from "@sveltejs/vite-plugin-svelte";
import vue from "@vitejs/plugin-vue";
import { defineConfig } from "vite";
import solid from "vite-plugin-solid";

export default defineConfig({
  // React 与 Solid 都用 JSX,Solid 的插件只处理自己的文件。
  plugins: [vue(), svelte(), solid({ include: /\.solid\.jsx$/ })],
});
