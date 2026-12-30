// 滚动条与边缘渐隐,实现见 packages/ui-core 的 base.css 与 scroll-fade 原语。
import type { SystemPage } from "./types.ts";

export const scrollbars: SystemPage = {
  id: "scrollbars",
  title: { en: "Scrollbars", zh: "滚动条" },
  description: {
    en: "A thin thumb that stays out of the way, and edges that fade where there is more to see.",
    zh: "细而不抢眼的滑块,加上还能继续滚动的一侧边缘渐隐。",
  },
  sections: [
    {
      id: "demo",
      title: { en: "Try it", zh: "试一下" },
      blocks: [{ kind: "scroll" }],
    },
    {
      id: "rules",
      title: { en: "Rules", zh: "原则" },
      blocks: [
        {
          kind: "list",
          items: [
            { en: "Every list that scrolls fades 48px toward the edges that have more to show. The true start and end stay crisp.", zh: "能滚动的列表朝还有内容的方向渐隐 48px,滚到头的一边保持实色。" },
            { en: "The fade is a scroll-driven CSS animation, with no JavaScript. Browsers without it show no fade, because a fixed mask would sit on edges with nothing past them.", zh: "渐隐是 scroll-driven 的 CSS 动画,不经过 JavaScript。不支持的浏览器不做渐隐,固定遮罩会盖住已经到头的边。" },
            { en: "The thumb rests at 4px with an 8% tint, darkens to 12% on hover and 16% while dragged.", zh: "滑块静止时 4px 宽、8% 叠色,悬停 12%,拖动 16%。" },
            { en: "Touch screens keep the native scrollbar and its momentum.", zh: "触屏沿用系统原生滚动条和惯性。" },
            { en: "A focused row stops clear of the fade, and the focus ring is never cropped. An edge with something pinned to it stays solid.", zh: "聚焦的行停在渐隐区之外,焦点环不被裁掉;贴着固定内容的一边保持实色。" },
          ],
        },
      ],
    },
  ],
};
