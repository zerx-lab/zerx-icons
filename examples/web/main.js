// 每个框架画同一行图标,浅色与深色各一遍,用来并排比对。悬停播放动画。
import "@zerx-icons/core/motion.css";
import { toSvg } from "@zerx-icons/core";
import { Plus } from "@zerx-icons/core/badges";
import { FileImage as ColorImage, Folder as ColorFolder } from "@zerx-icons/core/color";
import { FileImage as DuotoneImage } from "@zerx-icons/core/duotone";
import { Folder } from "@zerx-icons/core/line";
import { FileImage as SolidImage } from "@zerx-icons/core/solid";
import file from "@zerx-icons/svg/color/folder.svg";
import { createElement } from "react";
import { createRoot } from "react-dom/client";
import { render } from "solid-js/web";
import { mount } from "svelte";
import { createApp } from "vue";
import ReactRow from "./Row.react.jsx";
import SolidRow from "./Row.solid.jsx";
import SvelteRow from "./Row.svelte";
import VueRow from "./Row.vue";

const targets = {
  React: (target) => createRoot(target).render(createElement(ReactRow)),
  Vue: (target) => createApp(VueRow).mount(target),
  Svelte: (target) => mount(SvelteRow, { target }),
  Solid: (target) => render(SolidRow, target),
  core: (target) => {
    target.innerHTML = [
      toSvg(Folder, { size: 16 }),
      toSvg(Folder),
      toSvg(Folder, { strokeWidth: 1.5, class: "tint" }),
      toSvg(SolidImage),
      toSvg(DuotoneImage),
      toSvg(ColorImage, { id: "core" }),
      toSvg(ColorFolder, { size: 32, label: "文件夹", id: "core" }),
      toSvg(SolidImage, { size: 32, badge: Plus, badgeTone: "color", id: "core" }),
    ].join("");
  },
  svg: (target) => {
    target.innerHTML = `<img src="${file}" width="32" height="32" alt="文件夹">`;
  },
};

for (const theme of ["light", "dark"]) {
  const section = document.createElement("section");
  section.className = theme;
  for (const [name, start] of Object.entries(targets)) {
    const row = document.createElement("div");
    row.className = "row";
    const target = document.createElement("div");
    target.dataset.target = name;
    row.append(Object.assign(document.createElement("b"), { textContent: name }), target);
    section.append(row);
    start(target);
  }
  document.body.append(section);
}
