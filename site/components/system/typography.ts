// 字阶与字重,数值取自 token。
import { fontWeight, type TypeRoleName, typeScale } from "../../../packages/ui-core/src/tokens.ts";
import type { Bilingual } from "../meta.ts";
import type { SystemPage } from "./types.ts";

const ROLE_USE: Record<TypeRoleName, Bilingual> = {
  display: { en: "Page titles", zh: "页面标题" },
  title: { en: "Section and dialog titles", zh: "章节与对话框标题" },
  subtitle: { en: "Subheadings, chat bubbles", zh: "小标题、聊天气泡" },
  body: { en: "Text, rows, controls", zh: "正文、列表行、控件" },
  caption: { en: "Help text and errors", zh: "说明与错误文字" },
  micro: { en: "Key caps, counters, badges; one line only", zh: "键帽、计数、徽标,只用单行" },
};
const WEIGHT_USE: Record<keyof typeof fontWeight, Bilingual> = {
  normal: { en: "Text", zh: "正文" },
  semibold: { en: "Headings and selected items", zh: "标题与选中项" },
  bold: { en: "The page title only", zh: "只用于页面标题" },
};

const step = ({ size, lineHeight }: { size: number; lineHeight: number }) => `${size} / ${lineHeight}px`;

export const typography: SystemPage = {
  id: "typography",
  title: { en: "Typography", zh: "字体排版" },
  description: {
    en: "Six roles, three weights and two text colours. Hierarchy comes from size and weight.",
    zh: "六个字阶、三档字重、两种文字颜色。层级靠字号和字重区分。",
  },
  sections: [
    {
      id: "scale",
      title: { en: "Type scale", zh: "字阶" },
      blocks: [
        { kind: "typography" },
        {
          kind: "table",
          head: [
            { en: "Role", zh: "字阶" },
            { en: "Default", zh: "默认" },
            { en: "Compact", zh: "紧凑" },
            { en: "Used for", zh: "用于" },
          ],
          rows: (Object.keys(ROLE_USE) as TypeRoleName[]).map((role) => [role, step(typeScale.default[role]), step(typeScale.compact[role]), ROLE_USE[role]]),
        },
      ],
    },
    {
      id: "weights",
      title: { en: "Weights", zh: "字重" },
      blocks: [
        {
          kind: "text",
          text: {
            en: "Each weight comes with an optical size that keeps a label the same width when it turns semibold, so selecting an item does not move its neighbours.",
            zh: "每档字重配一个 optical size,文字变 semibold 时宽度基本不变,选中一项不会把旁边的内容推开。",
          },
        },
        {
          kind: "table",
          head: [
            { en: "Weight", zh: "字重" },
            { en: "wght", zh: "wght" },
            { en: "opsz", zh: "opsz" },
            { en: "Used for", zh: "用于" },
          ],
          rows: (Object.keys(WEIGHT_USE) as (keyof typeof WEIGHT_USE)[]).map((name) => [name, String(fontWeight[name].wght), String(fontWeight[name].opsz), WEIGHT_USE[name]]),
        },
      ],
    },
    {
      id: "rules",
      title: { en: "Rules", zh: "原则" },
      blocks: [
        {
          kind: "list",
          items: [
            { en: "Choose a role by purpose and never write a font size by hand.", zh: "按用途选字阶,不手写字号。" },
            { en: "Text is foreground or muted foreground, plus red for errors. No opacity steps in between.", zh: "文字只用前景色或次要前景色,错误用红色,不用透明度做中间档。" },
            { en: "No uppercase, no letter spacing, no small labels above titles.", zh: "不全大写,不加字距,标题上方不放小字标签。" },
            { en: "Inputs keep at least 16px on touch screens, or iOS zooms the page on focus.", zh: "触屏上输入框的字号不小于 16px,否则 iOS 聚焦时会放大页面。" },
          ],
        },
      ],
    },
  ],
};
