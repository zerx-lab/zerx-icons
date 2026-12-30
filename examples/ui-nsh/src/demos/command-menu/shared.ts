/** 这一组示例共用的数据:图标是 24 网格的路径。 */
import type { CommandMenuItemData } from "zerx-ui-nsh";

/** 内嵌面板的宽高上限,表面和阴影由外层的 `Surface` 给。 */
export const panel = "w-full max-w-[520px] max-h-[360px]";

export const icons = {
  file: "M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18",
  folder: "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
  search: "M10.5 4a6.5 6.5 0 1 1 0 13a6.5 6.5 0 1 1 0-13zM15.2 15.2L20 20",
  user: "M12 5a3.5 3.5 0 1 1 0 7a3.5 3.5 0 1 1 0-7zM5 20a7 7 0 0 1 14 0",
  theme: "M12 4a8 8 0 1 1 0 16a8 8 0 1 1 0-16zM12 4v16",
  trash: "M5 7h14M10 7V5h4v2M7 7l1 13h8l1-13",
  branch: "M7 5v14M7 15a8 8 0 0 0 10-8V5",
};

export const actions: CommandMenuItemData[] = [
  { value: "new-file", label: "New file", icon: icons.file, group: "Project" },
  { value: "new-folder", label: "New folder", icon: icons.folder, group: "Project" },
  { value: "search", label: "Search files", icon: icons.search, group: "Project" },
  { value: "invite", label: "Invite teammate", icon: icons.user, group: "Workspace" },
  { value: "toggle-theme", label: "Toggle theme", icon: icons.theme, group: "Workspace" },
  { value: "delete", label: "Delete project", icon: icons.trash, group: "Workspace", destructive: true },
];
