// 动效规则,内容与 docs/component-design.md 一致;时长与回弹取自 token。
import { spring } from "../../../packages/ui-core/src/tokens.ts";
import type { Bilingual } from "../meta.ts";
import type { SystemPage } from "./types.ts";

const ms = (seconds: number) => `${Math.round(seconds * 1000)}ms`;
const tier = (name: keyof typeof spring, usedFor: Bilingual) => [name, ms(spring[name].duration), String(spring[name].bounce), ms(spring[name].exit), usedFor];

export const motion: SystemPage = {
  id: "motion",
  title: { en: "Motion", zh: "动效" },
  description: {
    en: "Motion only explains change: where something came from, where it went, what was pressed.",
    zh: "动效只解释变化:从哪来、到哪去、按下了什么。",
  },
  sections: [
    {
      id: "tiers",
      title: { en: "Speed tiers", zh: "速度档" },
      blocks: [
        {
          kind: "text",
          text: {
            en: "Pick the tier by the size of the thing that moves, not by how important it is. Entrances use a spring; exits use an ease-out without bounce.",
            zh: "按移动物体的大小选档,不按组件的重要程度选。进场用弹簧,退场用不回弹的缓出曲线。",
          },
        },
        {
          kind: "table",
          head: [
            { en: "Tier", zh: "档" },
            { en: "Enter", zh: "进场" },
            { en: "Bounce", zh: "回弹" },
            { en: "Exit", zh: "退场" },
            { en: "Used for", zh: "用于" },
          ],
          rows: [
            tier("fast", { en: "Hover, press, focus ring, fades, tooltips, checks, menus opening", zh: "悬停、按压、焦点环、淡入淡出、tooltip、勾选、菜单打开" }),
            tier("moderate", { en: "Selection indicators, switch thumbs, drawers and other panels that must stop precisely", zh: "选中指示器、开关滑块、抽屉等要准确停位的面板" }),
            tier("slow", { en: "Large surfaces such as dialogs", zh: "对话框等大面积表面" }),
          ],
        },
        { kind: "springs" },
      ],
    },
    {
      id: "rules",
      title: { en: "Rules", zh: "原则" },
      blocks: [
        {
          kind: "list",
          items: [
            { en: "Response comes first: state changes in the frame of the input, and motion only catches up. Nothing blocks input while it plays.", zh: "响应先于动画:状态在输入的当帧就改变,动画只是跟上,期间不屏蔽输入。" },
            { en: "Anything can be interrupted: reversing or retargeting continues from the current position.", zh: "随时可以打断:反向或改目标时从当前位置继续,不跳回起点。" },
            { en: "What is lit is what gets clicked: highlight, focus and hit target always agree.", zh: "亮着的就是会被点中的:高亮、焦点与实际命中的对象始终一致。" },
            { en: "The more often it runs, the quieter it is.", zh: "越常用越克制:每天触发上百次的操作用最快一档,或者不加动画。" },
            { en: "The same kind of change uses the same primitive and the same tier everywhere.", zh: "同类同感:同一种变化在所有组件里用同一个原语、同一档速度。" },
          ],
        },
      ],
    },
    {
      id: "primitives",
      title: { en: "Primitives", zh: "原语" },
      blocks: [
        {
          kind: "table",
          head: [
            { en: "Primitive", zh: "原语" },
            { en: "Used for", zh: "用于" },
            { en: "Guarantees", zh: "保证" },
          ],
          rows: [
            ["Highlight", { en: "Hover across a set of options", zh: "一组选项的悬停" }, { en: "One highlight per list; it glides between neighbors and fades in place after a gap.", zh: "一组只有一个;相邻项之间滑动,经过空白后原地淡入。" }],
            ["Indicator", { en: "The selected item", zh: "当前选中项" }, { en: "One shared indicator that slides between options.", zh: "整组共用一个,在选项之间滑动。" }],
            ["Press", { en: "Every pressable control", zh: "所有可按的控件" }, { en: "Reacts in the frame it is pressed; shrinks 1px on each side.", zh: "按下当帧响应;每边向内收缩 1px。" }],
            ["Presence", { en: "Popups, toasts, dialogs", zh: "弹层、toast、对话框" }, { en: "Enters from the trigger, can reopen while leaving, unmounts after the exit.", zh: "从触发点方向进入,退场中可以重新打开,退场后才卸载。" }],
            ["Swap", { en: "Icon or label changes", zh: "图标或文字切换" }, { en: "Old and new move together; the container does not jump.", zh: "新旧同时进行,容器尺寸不跳动。" }],
            ["Collapse", { en: "Accordions and foldable groups", zh: "手风琴、可折叠分组" }, { en: "Opens to the measured height.", zh: "展开到量出的确切高度。" }],
          ],
        },
      ],
    },
    {
      id: "reduced-motion",
      title: { en: "Reduced motion", zh: "减少动态效果" },
      blocks: [
        {
          kind: "text",
          text: {
            en: "When the system asks for reduced motion, nothing moves or scales. Fades stay, and everything works the same.",
            zh: "系统要求减少动态效果时,没有位移和缩放,保留淡入淡出,功能不变。",
          },
        },
      ],
    },
  ],
};
