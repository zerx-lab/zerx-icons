// 悬停高亮的规则,实现见 packages/ui-core 的 highlight 原语。
import type { SystemPage } from "./types.ts";

export const fluidHover: SystemPage = {
  id: "fluid-hover",
  title: { en: "Fluid hover", zh: "滑动高亮" },
  description: {
    en: "A group of options shares one highlight that travels with the pointer, so what is lit is always what a click will hit.",
    zh: "一组选项共用一个高亮,跟着指针移动:亮着的永远是点下去会命中的那一项。",
  },
  sections: [
    {
      id: "demo",
      title: { en: "Try it", zh: "试一下" },
      blocks: [
        {
          kind: "text",
          text: {
            en: "Move across the list, pause in the gaps and click between two rows. The grid picks the item nearest to the pointer, so the space around cards is never dead.",
            zh: "在列表上划过,停在缝隙里,点两行之间试试。网格取离指针最近的一项,卡片周围的空白也点得中。",
          },
        },
        { kind: "hover" },
      ],
    },
    {
      id: "behavior",
      title: { en: "Behavior", zh: "行为" },
      blocks: [
        {
          kind: "list",
          items: [
            { en: "One highlight per group. It glides between neighbouring items on the fast tier.", zh: "一组只有一个高亮,相邻项之间用 fast 档滑动。" },
            { en: "Entering the group, or coming back after leaving it through empty space, fades the highlight in on the target. It does not slide over from where it was last.", zh: "指针刚进入,或经过空白后再进入时,高亮在目标项原地淡入,不从上一次的位置滑过来。" },
            { en: "Across a gap of 4px or less the highlight holds, and a click in the gap goes to the lit item. Wider empty space puts it out.", zh: "项间缝隙不超过 4px 时高亮保持,点击缝隙命中亮着的项;更大的空白处熄灭。" },
            { en: "The selected item takes no part in hover: the highlight neither slides out of it nor back into it.", zh: "选中项不参与悬停:高亮不从选中项滑出,也不滑回选中项。" },
            { en: "Keyboard movement and the pointer drive the same highlight. After a key press, scrolling does not steal it until the pointer moves again.", zh: "键盘与指针共用同一个高亮;键盘操作后,滚动不得让它跳走,直到指针再次移动。" },
            { en: "Disabled items never light up, touch screens show no highlight, and nothing is drawn before the items are measured.", zh: "禁用项不会亮;触屏没有悬停,不显示高亮;位置量好之前不显示。" },
            { en: "Moving the highlight repaints two items, the one it left and the one it reached, not the whole list.", zh: "高亮移动时只改离开和到达的两项,不重绘整个列表。" },
          ],
        },
      ],
    },
    {
      id: "when-not",
      title: { en: "When not to use it", zh: "什么时候不用" },
      blocks: [
        {
          kind: "list",
          items: [
            { en: "A wrong click would be costly: the wider hit area makes accidents easier.", zh: "点错的代价高时:可点范围变大,误触也更容易。" },
            { en: "Only some of the items can be clicked, or there is a lot of empty space between them.", zh: "只有一部分项可点,或项与项之间空白很大。" },
            { en: "Rows change place while you scroll or while data arrives.", zh: "滚动或数据到达时行会换位置。" },
          ],
        },
      ],
    },
  ],
};
