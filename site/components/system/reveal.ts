// 进场效果,类名见 packages/ui-core 的 base.css;速度档取自 token。
import { spring } from "../../../packages/ui-core/src/tokens.ts";
import type { SystemPage } from "./types.ts";

const ms = (seconds: number) => `${Math.round(seconds * 1000)}ms`;

export const reveal: SystemPage = {
  id: "reveal",
  title: { en: "Reveal", zh: "进场效果" },
  description: {
    en: "One class on a container brings its content in. Pure CSS: nothing is hidden before a script runs.",
    zh: "给容器加一个类,内容就依次进场。纯 CSS 实现,脚本运行前不会把内容藏起来。",
  },
  sections: [
    {
      id: "demo",
      title: { en: "Presets", zh: "预设" },
      blocks: [
        { kind: "reveal" },
        {
          kind: "table",
          head: [
            { en: "Class", zh: "类名" },
            { en: "Speed", zh: "速度档" },
            { en: "Used for", zh: "用于" },
          ],
          rows: [
            ["zx-reveal-landing", `slow (${ms(spring.slow.duration)})`, { en: "A page read once: the first block rises and scales in, later ones follow the scroll", zh: "只读一次的页面:首屏内容浮起放大,后续段落随滚动进场" }],
            ["zx-reveal-product", `moderate (${ms(spring.moderate.duration)})`, { en: "An app people return to: blocks fade in once, nothing moves on scroll", zh: "反复打开的应用:区块只淡入一次,滚动时不再动" }],
            ["zx-reveal-items", { en: "As its container", zh: "随外层" }, { en: "Children arrive one by one while the block stays still, for up to eight steps", zh: "区块本身不动,子元素逐个出现,最多错开 8 步" }],
          ],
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
            { en: "Scroll reveals belong on landing pages. In an app they are noise by the tenth visit.", zh: "滚动进场只用于落地页。在应用里,看到第十次就是干扰。" },
            { en: "Keep headers, sidebars and fixed elements outside the revealed container.", zh: "页头、侧栏和固定定位的元素放在进场容器外面。" },
            { en: "Add -subtle to either preset for shorter travel and smaller steps.", zh: "任一预设加 -subtle 后缀,位移和间隔都更小。" },
            { en: "With reduced motion the travel is dropped and the fade stays. Browsers without view() timelines show later sections still.", zh: "开启减少动态效果时去掉位移,保留淡入;不支持 view() timeline 的浏览器里,后续段落静止显示。" },
          ],
        },
      ],
    },
  ],
};
