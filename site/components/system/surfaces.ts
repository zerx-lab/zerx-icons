// 表面层级。颜色与阴影直接读 token 源文件:tokens.ts 不导出它们。
import type { SystemPage } from "./types.ts";

type Level = 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8;

const { colors, shadows } = (await Bun.file(new URL("../../../tokens/tokens.json", import.meta.url)).json()) as {
  colors: Record<`surface-${Level}`, { light: string; dark: string }>;
  shadows: { light: string[][]; dark: string[][] };
};

const levels = Array.from({ length: shadows.light.length }, (_, index) => (index + 1) as Level);

export const surfaces: SystemPage = {
  id: "surfaces",
  title: { en: "Surfaces", zh: "表面层级" },
  description: {
    en: "Eight levels of background, each paired with its own shadow, so a popup stands out wherever it opens.",
    zh: "八级背景,每级配一组阴影,弹层开在哪里都能从底色上分出来。",
  },
  sections: [
    {
      id: "demo",
      title: { en: "Levels", zh: "层级" },
      blocks: [
        {
          kind: "text",
          text: {
            en: "In light themes only the two lowest levels differ in colour and the shadow carries the elevation. In dark themes each level is a step lighter.",
            zh: "浅色下只有最低两级颜色不同,层次主要靠阴影;深色下每升一级就亮一档。",
          },
        },
        { kind: "surfaces", levels: levels.length },
        {
          kind: "table",
          head: [
            { en: "Token", zh: "token" },
            { en: "Light", zh: "浅色" },
            { en: "Dark", zh: "深色" },
            { en: "Shadow layers (light / dark)", zh: "阴影层数(浅 / 深)" },
          ],
          rows: levels.map((level) => [
            `surface-${level}`,
            colors[`surface-${level}`].light,
            colors[`surface-${level}`].dark,
            `${shadows.light[level - 1]?.length} / ${shadows.dark[level - 1]?.length}`,
          ]),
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
            { en: "A popup sits above what it opened from: count levels from the surface underneath, not from a fixed number. A menu that hard-codes its background disappears into a dialog of the same level.", zh: "弹层比打开它的表面高:从所在表面往上数,不写死层级。写死背景的菜单,到了同级的对话框里就和底色融在一起。" },
            { en: "Hover and selected are translucent overlays (black on light, white on dark), so they work on every level.", zh: "悬停与选中是半透明叠色(浅色叠黑,深色叠白),在任何一级上都成立。" },
            { en: "Nested rounded corners share a centre: the inner radius is the outer radius minus the space between them.", zh: "嵌套的圆角要同心:内层圆角等于外层圆角减去两者的间距。" },
            { en: "The accent marks focus and on-states only. Hover and selection stay neutral.", zh: "强调色只用于焦点与开启状态,悬停和选中保持中性色。" },
          ],
        },
      ],
    },
  ],
};
