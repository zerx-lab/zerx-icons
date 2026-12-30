/**
 * Toolbar 的框架无关部分。样式在 `styles/toolbar.css`,手感记录在 `components/toolbar/craft.md`。
 *
 * ```
 * <div {...toolbarAttrs({ label, orientation, variant, size })}>   ← toolbarBehavior(这个元素, { orientation, loop })
 *   <div data-part="highlight" aria-hidden="true" />
 *   ToolbarButton:本库 ghost `Button`(不传 size),属性合上 toolbarItemAttrs();
 *     图标按钮(给了 label):children 当 leadingIcon 传,另写 `data-icon-only=""`,尺寸跟着外层走;
 *     给了 label 时外面包 Tooltip(shortcut、side),自己的菜单打开时 `open={false}`。
 *   ToolbarToggle:ToolbarButton,`active={pressed}`,属性再合上 toolbarToggleAttrs({ type, pressed })。
 *   <div {...toolbarGroupAttrs({ type, label })}>…</div>
 *   <div {...toolbarSeparatorAttrs({ orientation })} />
 * </div>
 * ```
 *
 * 整条工具栏包在一个 `TooltipGroup` 里。分组值:框架持有数组,点开关时
 * `toolbarGroupToggle(values, value, type)`,`null` 表示不变;对外 single 传字符串,multiple 传数组。
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import * as highlight from "../primitives/highlight";
import * as roving from "../primitives/roving";

export type ToolbarOrientation = "horizontal" | "vertical";
export type ToolbarVariant = "outline" | "ghost";
export type ToolbarSize = "default" | "compact";
export type ToolbarGroupType = "single" | "multiple";

export interface ToolbarOptions {
  label?: string;
  /** 默认 `horizontal`。 */
  orientation?: ToolbarOrientation;
  /** 默认 `true`。 */
  loop?: boolean;
  /** 默认 `outline`。 */
  variant?: ToolbarVariant;
  size?: ToolbarSize;
  /** 默认横向 `top`、纵向 `right`。 */
  tooltipSide?: "top" | "right" | "bottom" | "left";
}

export interface ToolbarToggleOptions {
  pressed?: boolean;
  defaultPressed?: boolean;
  onPressedChange?: (pressed: boolean) => void;
  value?: string;
}

export interface ToolbarGroupOptions {
  type?: ToolbarGroupType;
  value?: string | readonly string[];
  defaultValue?: string | readonly string[];
  onValueChange?: (value: string | string[]) => void;
  label?: string;
}

export function toolbarAttrs({ label, orientation = "horizontal", variant = "outline", size }: ToolbarOptions = {}): Attrs {
  return {
    class: "zx-toolbar",
    role: "toolbar",
    "aria-label": label,
    "aria-orientation": orientation === "vertical" ? "vertical" : undefined,
    "data-orientation": orientation,
    "data-variant": variant,
    "data-zx-size": size,
  };
}

export function toolbarItemAttrs(): Attrs {
  return { "data-toolbar-item": "" };
}

export function toolbarToggleAttrs({ type, pressed }: { type?: ToolbarGroupType; pressed: boolean }): Attrs {
  const on = { "data-toolbar-on": flag(pressed) };
  return type === "single"
    ? { ...on, role: "radio", "aria-checked": String(pressed) }
    : { ...on, "aria-pressed": String(pressed) };
}

export function toolbarGroupAttrs({ type, label }: Pick<ToolbarGroupOptions, "type" | "label">): Attrs {
  return {
    "data-part": "group",
    role: type === "single" ? "radiogroup" : "group",
    "aria-label": label,
  };
}

export function toolbarSeparatorAttrs({ orientation = "horizontal" }: { orientation?: ToolbarOrientation } = {}): Attrs {
  return {
    "data-part": "separator",
    role: "separator",
    "aria-orientation": orientation === "horizontal" ? "vertical" : "horizontal",
  };
}

/** 单选组不会清空:点已选项返回 `null`。 */
export function toolbarGroupToggle(values: readonly string[], value: string, type: ToolbarGroupType): string[] | null {
  const on = values.includes(value);
  if (type === "single") return on ? null : [value];
  return on ? values.filter((other) => other !== value) : [...values, value];
}

export type ToolbarBehaviorOptions = Pick<ToolbarOptions, "orientation" | "loop">;

const ITEMS = "[data-toolbar-item]";

/** 整条一个高亮、一个 Tab 停靠点。按下的开关带 `data-toolbar-on`,不参与悬停。 */
export function toolbarBehavior(root: HTMLElement, initial: ToolbarBehaviorOptions = {}): Behavior<ToolbarBehaviorOptions> {
  const hoverOptions = ({ orientation }: ToolbarBehaviorOptions): highlight.HighlightOptions => ({
    items: ITEMS,
    axis: orientation === "vertical" ? "y" : "x",
    isSelected: (item) => item.hasAttribute("data-toolbar-on"),
  });
  const keyOptions = ({ orientation = "horizontal", loop }: ToolbarBehaviorOptions): roving.RovingOptions => ({
    items: ITEMS,
    orientation,
    loop: loop ?? true,
    itemsOnly: true,
  });
  const hover = highlight.behavior(root, hoverOptions(initial));
  const keys = roving.behavior(root, keyOptions(initial));
  // 按下状态不在高亮观察的属性里,而非受控开关只重渲染自己,不能指望 `update()`。
  const pressed = new MutationObserver(() => hover.remeasure());
  pressed.observe(root, { subtree: true, attributes: true, attributeFilter: ["data-toolbar-on"] });

  return {
    update(next) {
      hover.update(hoverOptions(next));
      keys.update(keyOptions(next));
    },
    destroy() {
      pressed.disconnect();
      hover.destroy();
      keys.destroy();
    },
  };
}
