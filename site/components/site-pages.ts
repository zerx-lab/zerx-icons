// 站点的各个版块:页头导航与组件区左栏共用。
import type { MessageKey } from "../i18n.ts";

export const PAGES = [
  { page: "icons", path: "icons/", label: "icons" },
  { page: "effects", path: "effects/", label: "effects" },
  { page: "components", path: "components/", label: "components" },
  { page: "docs", path: "docs/", label: "docs" },
] as const satisfies { page: string; path: string; label: MessageKey }[];
