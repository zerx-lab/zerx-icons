/**
 * Dropdown 的框架无关部分。引擎在 `components/menu.ts`,样式在 `styles/dropdown.css`,
 * 手感记录在 `components/dropdown/craft.md`。
 *
 * 通用约定
 * - `id` 是框架生成的稳定 id(useId 一类),trigger 与面板的 id 由它派生。
 * - 可选的布尔属性 `checked` 默认必须是 `undefined`(Vue 要显式写 `default: undefined`)。
 * - 行为在元素挂上时创建,每次渲染后 `update` 传完整选项,卸下时 `destroy`。
 * - `[...]` 是条件部件。行内部件(leading、icon、text、check、shortcut)、搜索框内部和
 *   弹层内部结构见 `menu.ts` 顶部的标记。
 * - 表面层级:从上下文读 `substrate`(页面 1,对话框由 Dialog 提供),
 *   面板向后代提供 `menuSurface(substrate)`。子菜单以父面板提供的值作 `substrate`。
 * - `size`:面板属性函数的 `size` 取离得最近的一个(组件自己的,否则根上的);都没有就不传,
 *   弹层会照抄锚点所在处的 `data-zx-size`、圆角、主题和书写方向。
 *
 * 常驻面板
 * ```
 * const menu = createDropdownMenu()                    只为了给面板里的子菜单当父级
 * <div {...dropdownAttrs(...)}>                        ← dropdownBehavior(这个元素, { menu, multiple })
 *   [<div {...dropdownSearchAttrs()}>…</div>]          必须是第一个子元素
 *   非 multiple:<div data-part="indicator" aria-hidden="true" />
 *   multiple:   <div data-part="merge-layer" aria-hidden="true" />
 *   <div data-part="highlight" aria-hidden="true" />
 *   <div data-part="focus-ring" aria-hidden="true" />
 *   MenuItem、DropdownSub、DropdownLabel、DropdownSeparator、[DropdownEmpty]
 * </div>
 * ```
 *
 * DropdownMenu(不渲染元素):`const menu = createDropdownMenu()`,保存 `open`,向后代提供
 * `{ menu, open, setOpen, id, size, disabled }`。trigger 行为拿到的 `disabled` 是根的与自己的任一为真。
 *
 * DropdownTrigger(不渲染自己的元素):属性和行为加到唯一的子元素上。
 * ```
 * <Button {...dropdownTriggerAttrs({ id, open, disabled, size })}>   ← dropdownTriggerBehavior
 * ```
 * `Button` 靠 `aria-haspopup` + `aria-expanded` 保持按下外观。子元素自己的 `id` 不能覆盖这里的。
 *
 * DropdownContent:`open` 为真时挂载,关闭后保留到 `onExitComplete`,渲染进 portal。
 * ```
 * <div {...dropdownShieldAttrs()} />                    紧挨在定位层前面
 * <div {...dropdownPositionerAttrs()}>                  ← dropdownContentBehavior(这个元素)
 *   <div {...dropdownContentAttrs({ id, size, substrate })}>
 *     <div data-part="viewport">
 *       <div data-part="list">
 *         [DropdownSearch]
 *         非 multiple:<div data-part="indicator" aria-hidden="true" />
 *         multiple:   <div data-part="merge-layer" aria-hidden="true" />
 *         <div data-part="highlight" aria-hidden="true" />
 *         MenuItem、DropdownSub、DropdownLabel、DropdownSeparator、[DropdownEmpty]
 *       </div>
 *     </div>
 *     <div data-part="scrollbar" aria-hidden="true"><div data-part="thumb" /></div>
 *   </div>
 * </div>
 * ```
 * 框架在这里向后代提供 `{ multiple, substrate: menuSurface(substrate) }`;行挂在 `list` 里,
 * 分组容器(如 radio group)只能是不产生盒子的上下文,不加 DOM 层。
 *
 * MenuItem:`<div {...menuItemAttrs({ ...props, multiple })}>` ← menuItemBehavior(行, { onSelect })
 *
 * DropdownSub(不渲染元素):`const sub = createDropdownMenu(parent.menu)`,保存 `open`,
 * 向后代提供 `{ menu: sub, open, setOpen, id }`。父级是所在菜单或常驻面板的 `menu`。
 *
 * DropdownSubTrigger:MenuItem 的行标记(无勾、无快捷键),末尾加 chevron。
 * ```
 * <div {...dropdownSubTriggerAttrs({ id, open, value, label, disabled })}>  ← dropdownSubTriggerBehavior
 * ```
 *
 * DropdownSubContent:与 DropdownContent 同样的结构和挂载规则,挂到同一个 portal 容器
 * (不嵌在父弹层里),不渲染遮挡层。
 * ```
 * <div {...dropdownPositionerAttrs({ sub: true })}>     ← dropdownSubContentBehavior
 *   <div {...dropdownSubContentAttrs({ id, size, substrate })}>…
 * ```
 *
 * DropdownSearch
 * ```
 * <div {...dropdownSearchAttrs()}>                       ← dropdownSearchBehavior(带子, { open, value,
 *                                                          clearOnClose, onValueChange });
 *                                                          `open` 传所在弹层的打开状态,常驻面板不传
 *   <svg>glyphs.search</svg>
 *   <input type="text" {...dropdownSearchInputAttrs({ placeholder, autoFocus })} value={value}
 *          placeholder={placeholder} oninput={…onValueChange} autocomplete="off"
 *          autocorrect="off" autocapitalize="off" spellcheck="false" />
 * </div>
 * ```
 * 过滤由使用者做:只渲染命中的行,示例用 `filterByQuery`。由查询新建时用 `canCreate`,
 * 在所有匹配之后追加一行 MenuItem:图标 `glyphs.plus`,`label={createItemLabel(query)}`,
 * 不给 `checked`,`closeOnClick={!multiple}`;选中后把新项加入列表并勾上,清空查询。
 *
 * DropdownEmpty:`<div {...dropdownEmptyAttrs()}>`,没有任何行(含新建行)时才渲染。
 * DropdownLabel:`<div {...dropdownLabelAttrs()}>`。DropdownSeparator:`<div {...dropdownSeparatorAttrs()} />`。
 */
import { flag, type Attrs } from "../attrs";
import {
  menuPopupAttrs,
  menuSurface,
  type MenuAlign,
  type MenuPanelOptions,
  type MenuPopupAttrsOptions,
  type MenuPopupOptions,
  type MenuSide,
  type MenuSize,
} from "./menu";

export {
  canCreate,
  createItemLabel,
  createMenu as createDropdownMenu,
  filterByQuery,
  menuCheckPath,
  menuEmptyAttrs as dropdownEmptyAttrs,
  menuIds as dropdownIds,
  menuItemAttrs,
  menuItemBehavior,
  menuLabelAttrs as dropdownLabelAttrs,
  menuPanelBehavior as dropdownBehavior,
  menuPopupBehavior as dropdownContentBehavior,
  menuPopupBehavior as dropdownSubContentBehavior,
  menuPositionerAttrs as dropdownPositionerAttrs,
  menuSearchAttrs as dropdownSearchAttrs,
  menuSearchBehavior as dropdownSearchBehavior,
  menuSearchInputAttrs as dropdownSearchInputAttrs,
  menuSeparatorAttrs as dropdownSeparatorAttrs,
  menuShieldAttrs as dropdownShieldAttrs,
  menuSubTriggerAttrs as dropdownSubTriggerAttrs,
  menuSubTriggerBehavior as dropdownSubTriggerBehavior,
  menuSurface,
  menuTriggerBehavior as dropdownTriggerBehavior,
  Menu as DropdownMenuState,
} from "./menu";
export type {
  MenuItemBehaviorOptions,
  MenuItemOptions,
  MenuSearchOptions as DropdownSearchBehaviorOptions,
  MenuSubTriggerOptions as DropdownSubTriggerBehaviorOptions,
  MenuTriggerOptions as DropdownTriggerBehaviorOptions,
} from "./menu";
export type DropdownBehaviorOptions = MenuPanelOptions;
export type DropdownContentBehaviorOptions = MenuPopupOptions;

export type DropdownSize = MenuSize;

export interface DropdownOptions {
  "aria-label"?: string | undefined;
  /** 可选行变为复选行。 */
  multiple?: boolean | undefined;
  size?: DropdownSize | undefined;
}

export interface DropdownMenuOptions {
  open?: boolean | undefined;
  defaultOpen?: boolean | undefined;
  onOpenChange?: ((open: boolean) => void) | undefined;
  disabled?: boolean | undefined;
  size?: DropdownSize | undefined;
}

export interface DropdownTriggerOptions {
  disabled?: boolean | undefined;
  openOnHover?: boolean | undefined;
  /** ms,默认 100。 */
  delay?: number | undefined;
  /** ms,默认 0。 */
  closeDelay?: number | undefined;
}

export interface DropdownContentOptions {
  multiple?: boolean | undefined;
  /** 默认 `bottom`。 */
  side?: MenuSide | undefined;
  /** 默认 `start`。 */
  align?: MenuAlign | undefined;
  /** 默认 6。 */
  sideOffset?: number | undefined;
  collisionBoundary?: Element | null | undefined;
  /** 默认 0。 */
  collisionPadding?: number | undefined;
  width?: number | undefined;
}

export interface DropdownSubOptions {
  open?: boolean | undefined;
  defaultOpen?: boolean | undefined;
  onOpenChange?: ((open: boolean) => void) | undefined;
}

export interface DropdownSubTriggerOptions {
  value: string;
  label: string;
  disabled?: boolean | undefined;
}

export interface DropdownSubContentOptions {
  multiple?: boolean | undefined;
  /** 默认 6。 */
  sideOffset?: number | undefined;
  /** 默认 -4。 */
  alignOffset?: number | undefined;
  /** 默认 224。 */
  width?: number | undefined;
}

export interface DropdownSearchOptions {
  value?: string | undefined;
  /** 默认 `""`。 */
  defaultValue?: string | undefined;
  onValueChange?: ((value: string) => void) | undefined;
  /** 默认 `Search…`。 */
  placeholder?: string | undefined;
  /** 默认 `true`。 */
  autoFocus?: boolean | undefined;
  /** 默认 `true`。 */
  clearOnClose?: boolean | undefined;
}

/** 这几个部件没有自己的属性,只有框架侧的子节点。 */
export type DropdownEmptyOptions = Record<never, never>;
export type DropdownLabelOptions = Record<never, never>;
export type DropdownSeparatorOptions = Record<never, never>;

export function dropdownAttrs({
  "aria-label": label,
  multiple,
  size,
  substrate,
}: DropdownOptions & { substrate?: number | undefined } = {}): Attrs {
  return {
    class: "zx-menu zx-dropdown",
    role: "group",
    "aria-label": label,
    "data-multiple": flag(multiple),
    "data-surface": String(menuSurface(substrate)),
    "data-zx-size": size,
  };
}

export function dropdownTriggerAttrs({
  id,
  open,
  disabled,
  size,
}: {
  id: string;
  open: boolean;
  disabled?: boolean | undefined;
  size?: DropdownSize | undefined;
}): Attrs {
  return {
    id: `${id}-trigger`,
    ...(disabled && { disabled: true }),
    "aria-haspopup": "menu",
    "aria-expanded": String(open),
    "aria-controls": open ? `${id}-content` : undefined,
    "data-popup-open": flag(open),
    "data-zx-size": size,
  };
}

export function dropdownContentAttrs(options: Omit<MenuPopupAttrsOptions, "sub">): Attrs {
  return menuPopupAttrs(options);
}

export function dropdownSubContentAttrs(options: Omit<MenuPopupAttrsOptions, "sub">): Attrs {
  return menuPopupAttrs({ ...options, sub: true });
}
