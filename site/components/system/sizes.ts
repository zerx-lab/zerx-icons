// 两档尺寸与圆角,数值取自 token。
import { radius, type RadiusName, size } from "../../../packages/ui-core/src/tokens.ts";
import type { Bilingual } from "../meta.ts";
import type { SystemPage } from "./types.ts";

const kebab = (name: string) => name.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`);
const px = (value: number) => `${value}px`;

const SIZE_USE: Record<keyof typeof size.default, Bilingual> = {
  control: { en: "Height of buttons, inputs, triggers, tabs and menu rows", zh: "按钮、输入框、触发器、标签页与菜单行的高度" },
  icon: { en: "Icon box", zh: "图标尺寸" },
  padControl: { en: "Inline padding of bounded controls", zh: "有边界控件的左右内边距" },
  padRow: { en: "Inline padding of list rows", zh: "列表行的左右内边距" },
  gap: { en: "Space between controls", zh: "控件间距" },
  segmentItem: { en: "Item height inside a segmented control", zh: "分段控件里单项的高度" },
  segmentPad: { en: "Padding around the segments", zh: "分段控件的内边距" },
  touchField: { en: "Minimum font size of inputs on touch screens", zh: "触屏上输入框的最小字号" },
};

const RADIUS_USE: Record<keyof typeof radius.rounded, Bilingual> = {
  item: { en: "Rows, highlights", zh: "列表项、高亮" },
  control: { en: "Buttons and inputs", zh: "按钮、输入框" },
  container: { en: "Panels, popups, cards", zh: "面板、弹层、卡片" },
  focus: { en: "Focus ring", zh: "焦点环" },
  merged: { en: "Merged selection blocks", zh: "连成一片的选中块" },
  key: { en: "Keyboard caps, under every shape", zh: "键帽,任何形状下都不变" },
};

export const sizes: SystemPage = {
  id: "sizes",
  title: { en: "Sizes", zh: "尺寸" },
  description: {
    en: "Two densities. Everything steps down together: height, type, icon, padding and gap.",
    zh: "两档密度。高度、字号、图标、内边距和间距一起缩小。",
  },
  sections: [
    {
      id: "demo",
      title: { en: "Default and compact", zh: "默认与紧凑" },
      blocks: [
        {
          kind: "text",
          text: {
            en: "A popup row is as tall as the trigger that opened it, because both use the same control height.",
            zh: "弹层里的行和打开它的触发器一样高,因为两者用同一个控件高度。",
          },
        },
        { kind: "sizes" },
        {
          kind: "table",
          head: [
            { en: "CSS variable", zh: "CSS 变量" },
            { en: "Default", zh: "默认" },
            { en: "Compact", zh: "紧凑" },
            { en: "Used for", zh: "用于" },
          ],
          rows: (Object.keys(SIZE_USE) as (keyof typeof SIZE_USE)[]).map((key) => [`--zx-${kebab(key)}`, px(size.default[key]), px(size.compact[key]), SIZE_USE[key]]),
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
            { en: "Density belongs to a region, not to a single control: set it on the container and menus opened from it follow.", zh: "密度按区域设置,不逐个控件设置:设在容器上,从里面打开的菜单跟着走。" },
            { en: "A component’s own size prop wins over the region, and the region wins over the default.", zh: "组件自己的 size 属性优先于区域设置,区域设置优先于默认值。" },
            { en: "Compact also halves the gap: density is spacing as much as height.", zh: "紧凑档的间距同样减半:密度既是高度,也是间距。" },
          ],
        },
      ],
    },
    {
      id: "radius",
      title: { en: "Corner radius", zh: "圆角" },
      blocks: [
        {
          kind: "table",
          head: [{ en: "Role", zh: "用途" }, ...(Object.keys(radius) as RadiusName[]).map((name) => ({ en: name, zh: name })), { en: "Applies to", zh: "适用于" }],
          rows: (Object.keys(RADIUS_USE) as (keyof typeof RADIUS_USE)[]).map((role) => [role, ...(Object.keys(radius) as RadiusName[]).map((name) => px(radius[name][role])), RADIUS_USE[role]]),
        },
      ],
    },
  ],
};
