/**
 * Button 的框架无关部分。样式在 `styles/button.css`(它引入 `kbd.css`),手感记录在
 * `components/button/craft.md`。
 *
 * 标记(各框架必须一致),`state = buttonState(options)`:
 *
 * ```
 * <{state.tag} {...buttonAttrs(options)} {...state.native}>      ← buttonBehavior
 *   <span data-part="surface" aria-hidden="true"></span>
 *   <span data-part="content">
 *     state.iconOnly:
 *       <span data-part="icon">{children}</span>
 *     否则:
 *       state.leadingIcon:  <span data-part="leading-icon" aria-hidden="true">{leadingIcon}</span>
 *       <span data-part="label">{children}</span>
 *       state.trailingIcon: <span data-part="trailing-icon" aria-hidden="true">{trailingIcon}</span>
 *       state.caps.length:
 *         <span data-part="shortcut" {...kbdGroupAttrs()} dir="ltr" aria-hidden="true">
 *           逐项:<kbd {...kbdAttrs({ tone: state.capTone, text: cap })}>{cap}</kbd>
 *         </span>
 *     loading:
 *       <span data-part="spinner" aria-hidden="true">
 *         <svg viewBox="0 0 16 16"><g><circle cx="8" cy="8" r="6.25" pathLength="100" /></g></svg>
 *       </span>
 *   </span>
 * </{state.tag}>
 * ```
 *
 * - loading 时其余内容照常渲染(样式把它们变透明),按钮宽度才不会变。
 * - 使用者传的类名和属性写在根上,类名接在 `zx-button` 之后;`aria-haspopup` 与
 *   `aria-expanded` 原样透传,样式据此固定成“保持按下”色。
 * - `onClick` 直接绑在根上:禁用与 loading 时原生按钮不派发点击,链接没有 `href`
 *   且不接收指针事件。
 * - 链接不加 `role`。
 * - 挂载时 `buttonBehavior(root, options)`,`disabled`、`loading` 变化时 `update`,
 *   卸载时 `destroy`;`href` 从有到无会换根元素,要重新挂载行为。
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import * as press from "../primitives/press";
import { ariaKeyShortcuts, splitShortcut, type KbdTone } from "./kbd";

export type ButtonVariant = "primary" | "secondary" | "tertiary" | "ghost" | "destructive";

export type ButtonSize = "default" | "compact" | "icon" | "icon-compact";

export interface ButtonOptions {
  variant?: ButtonVariant;
  /** 不传时高度跟随外层的 `data-zx-size`;icon 两档只能显式指定。 */
  size?: ButtonSize;
  loading?: boolean;
  /** 固定成“保持按下”色。 */
  active?: boolean;
  disabled?: boolean;
  /** 是否传了 `leadingIcon` 节点。 */
  leadingIcon?: boolean;
  /** 是否传了 `trailingIcon` 节点。 */
  trailingIcon?: boolean;
  /** 只显示,按所写拆成键帽,不做平台换算,不绑定按键。 */
  shortcut?: string | readonly string[];
  href?: string;
  external?: boolean;
  type?: "button" | "submit" | "reset";
  /** 可访问名称;仅图标按钮必传。 */
  label?: string;
}

/** 根元素上非 `class` / `data-*` / `aria-*` 的原生属性。 */
export interface ButtonNativeProps {
  type?: "button" | "submit" | "reset";
  disabled?: boolean;
  href?: string;
  target?: "_blank";
  rel?: "noopener noreferrer";
}

export interface ButtonState {
  tag: "button" | "a";
  native: ButtonNativeProps;
  iconOnly: boolean;
  leadingIcon: boolean;
  trailingIcon: boolean;
  /** 没有快捷键或是 icon 尺寸时为空。 */
  caps: readonly string[];
  capTone: KbdTone;
}

const NO_CAPS: readonly string[] = [];

function isIconOnly(size: ButtonSize | undefined): boolean {
  return size === "icon" || size === "icon-compact";
}

function capsOf({ size, shortcut }: ButtonOptions): readonly string[] {
  if (!shortcut || isIconOnly(size)) return NO_CAPS;
  return typeof shortcut === "string" ? splitShortcut(shortcut) : shortcut.filter(Boolean);
}

function nativeProps({ href, external, type = "button", disabled, loading }: ButtonOptions): ButtonNativeProps {
  const inert = Boolean(disabled || loading);
  if (href === undefined) return { type, disabled: inert };
  // 禁用的链接去掉 `href`,才不可聚焦、不可打开。
  if (inert) return {};
  return external ? { href, target: "_blank", rel: "noopener noreferrer" } : { href };
}

export function buttonState(options: ButtonOptions): ButtonState {
  const iconOnly = isIconOnly(options.size);
  return {
    tag: options.href === undefined ? "button" : "a",
    native: nativeProps(options),
    iconOnly,
    leadingIcon: !iconOnly && Boolean(options.leadingIcon),
    trailingIcon: !iconOnly && Boolean(options.trailingIcon),
    caps: capsOf(options),
    capTone: (options.variant ?? "primary") === "primary" ? "inverted" : "default",
  };
}

export function buttonAttrs(options: ButtonOptions): Attrs {
  const { variant = "primary", size, loading, active, disabled, href, label } = options;
  const iconOnly = isIconOnly(size);
  const caps = capsOf(options);
  return {
    class: "zx-button",
    "data-variant": variant,
    // 组件自己的尺寸优先于外层:在根上重设尺寸 token。
    "data-zx-size": size && (size === "compact" || size === "icon-compact" ? "compact" : "default"),
    "data-icon-only": flag(iconOnly),
    // 图标一侧的 padding 少 4px;键帽占尾部图标的位置。
    "data-leading": flag(!iconOnly && options.leadingIcon),
    "data-trailing": flag((!iconOnly && options.trailingIcon) || caps.length > 0),
    "data-active": flag(active),
    "aria-busy": loading ? "true" : undefined,
    "aria-disabled": href !== undefined && (disabled || loading) ? "true" : undefined,
    "aria-label": label,
    "aria-keyshortcuts": caps.length > 0 ? ariaKeyShortcuts(caps) : undefined,
  };
}

export type ButtonBehaviorOptions = Pick<ButtonOptions, "disabled" | "loading">;

/** 按下反馈:指针与键盘都写 `data-pressed`。点击本身走原生事件。 */
export function buttonBehavior(
  root: HTMLElement,
  options: ButtonBehaviorOptions = {},
): Behavior<ButtonBehaviorOptions> {
  const pressing = press.behavior(root, { disabled: options.disabled || options.loading });
  return {
    update(next) {
      pressing.update({ disabled: next.disabled || next.loading });
    },
    destroy: pressing.destroy,
  };
}
