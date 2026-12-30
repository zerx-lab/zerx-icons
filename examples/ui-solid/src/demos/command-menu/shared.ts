/** 这一组示例共用的数据与内嵌面板外观(表面、阴影、圆角、最大高由外层给)。 */
import type { CommandMenuItemData } from "@zerx-ui/solid";
import { createComponent, type JSX } from "solid-js";
import { Dynamic } from "solid-js/web";

export const panel: JSX.CSSProperties = {
  display: "flex",
  "flex-direction": "column",
  width: "100%",
  "max-width": "520px",
  "max-height": "360px",
  "border-radius": "var(--zx-radius-container)",
  background: "var(--zx-surface-3)",
  "box-shadow": "var(--zx-shadow-3)",
};

/** 图标路径。 */
export const icons = {
  file: "M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18",
  folder: "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
  search: "M10.5 4a6.5 6.5 0 1 1 0 13a6.5 6.5 0 1 1 0-13zM15.2 15.2L20 20",
  user: "M12 5a3.5 3.5 0 1 1 0 7a3.5 3.5 0 1 1 0-7zM5 20a7 7 0 0 1 14 0",
  theme: "M12 4a8 8 0 1 1 0 16a8 8 0 1 1 0-16zM12 4v16",
  trash: "M5 7h14M10 7V5h4v2M7 7l1 13h8l1-13",
  branch: "M7 5v14M7 15a8 8 0 0 0 10-8V5",
};

function icon(d: string): JSX.Element {
  return createComponent(Dynamic, {
    component: "svg",
    viewBox: "0 0 24 24",
    fill: "none",
    stroke: "currentColor",
    "stroke-linecap": "round",
    "stroke-linejoin": "round",
    get children() {
      return createComponent(Dynamic, { component: "path", d });
    },
  });
}

/** `icon` 是 getter:每处渲染各建一份节点,同一份数据可以同时画在两个面板里。 */
export function withIcon<T extends object>(item: T, d: string): T & { readonly icon: JSX.Element } {
  return Object.defineProperty(item, "icon", { get: () => icon(d), enumerable: true }) as T & {
    readonly icon: JSX.Element;
  };
}

export const actions: CommandMenuItemData[] = [
  withIcon({ value: "new-file", label: "New file", group: "Project" }, icons.file),
  withIcon({ value: "new-folder", label: "New folder", group: "Project" }, icons.folder),
  withIcon({ value: "search", label: "Search files", group: "Project" }, icons.search),
  withIcon({ value: "invite", label: "Invite teammate", group: "Workspace" }, icons.user),
  withIcon({ value: "toggle-theme", label: "Toggle theme", group: "Workspace" }, icons.theme),
  withIcon({ value: "delete", label: "Delete project", group: "Workspace", destructive: true }, icons.trash),
];
