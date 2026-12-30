// 组件区的全局设置项。页面生成(Bun)与客户端共用,不能引用 DOM。
import { PALETTE } from "../../compiler/paint.ts";

/** 7 个组件目标。`siteId` 是图标页等处用的框架 id,两边共用一份记忆。 */
export const TARGETS = [
  { id: "react", name: "React", web: true, siteId: "react" },
  { id: "vue", name: "Vue", web: true, siteId: "vue" },
  { id: "svelte", name: "Svelte", web: true, siteId: "svelte" },
  { id: "solid", name: "Solid", web: true, siteId: "solid" },
  { id: "gpui", name: "GPUI Kit", web: false, siteId: "gpui-kit" },
  { id: "nsh", name: "NSH", web: false, siteId: "nsh" },
  { id: "brayer", name: "Brayer", web: false, siteId: "brayer" },
] as const;
export type Target = (typeof TARGETS)[number]["id"];

export const THEMES = ["system", "light", "dark"] as const;
export const RADII = ["rounded", "pill", "sharp"] as const;
export const SIZES = ["default", "compact"] as const;
/** 第一个是默认强调色,与 token 里的默认值一致。 */
export const ACCENTS = {
  blue: "#6B97FF",
  violet: PALETTE.violet[4],
  pink: PALETTE.pink[4],
  orange: PALETTE.orange[4],
  green: PALETTE.green[4],
} as const;
export type Accent = keyof typeof ACCENTS;

export const SETTINGS = {
  framework: TARGETS.map(({ id }) => id),
  theme: THEMES,
  accent: Object.keys(ACCENTS) as Accent[],
  radius: RADII,
  size: SIZES,
} as const;
export type Setting = keyof typeof SETTINGS;

/** 每项设置写在根元素的哪个属性上;样式据此显示对应内容。 */
export const ATTRIBUTES: Record<Setting, string> = {
  framework: "data-framework",
  theme: "data-theme-setting",
  accent: "data-accent",
  radius: "data-zx-radius",
  size: "data-zx-size",
};

/** playground 下拉里的取值按句首大写显示:`topRight` → `Top right`,`XL` 保持原样。 */
export function sentenceCase(value: string): string {
  const words = value.replace(/[-_]+/g, " ").replace(/(?<=[a-z])[A-Z](?=[a-z]|$)/g, (letter) => ` ${letter.toLowerCase()}`);
  return words.charAt(0).toUpperCase() + words.slice(1);
}

/** 单键快捷键;按住 Shift 反向切换。 */
export const SHORTCUTS: Record<Setting, string> = { framework: "F", theme: "T", accent: "A", radius: "R", size: "S" };

export interface LiveConfig {
  theme: "light" | "dark";
  accent: string;
  radius: (typeof RADII)[number];
  size: (typeof SIZES)[number];
}
