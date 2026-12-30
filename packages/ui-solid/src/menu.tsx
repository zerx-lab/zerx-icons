/**
 * 各个菜单组件(dropdown、context-menu、select、combobox、autocomplete、command-menu)共用的
 * 上下文、行和弹层标记。包内使用,不单独导出。
 */
import { cx, type Attrs } from "@zerx-ui/core/attrs";
import type { BehaviorFactory } from "@zerx-ui/core/behavior";
import {
  menuCheckPath,
  menuFormBehavior,
  menuItemAttrs,
  menuItemBehavior,
  menuNativeAttrs,
  menuPopupBehavior,
  menuPositionerAttrs,
  menuShieldAttrs,
  menuSurface,
  type Menu,
  type MenuItemBehaviorOptions,
  type MenuItemOptions,
  type MenuPopupHandle,
  type MenuPopupOptions,
  type MenuSize,
} from "@zerx-ui/core/menu";
import {
  batch,
  children,
  createContext,
  createEffect,
  createMemo,
  createSignal,
  createUniqueId,
  For,
  onCleanup,
  Show,
  splitProps,
  untrack,
  useContext,
  type Accessor,
  type JSX,
  type Setter,
} from "solid-js";
import {
  createBehavior,
  createControllable,
  createHeld,
  domAttrs,
  mergeRefs,
  Portal,
  SurfaceContext,
  type BehaviorBinding,
} from "./adapter.ts";
import { KbdGroup } from "./kbd.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/menu.css";

/** 一个弹出菜单(根或子菜单)的状态,触发器和弹层从这里取。 */
export interface MenuContextValue {
  menu: Menu;
  open: Accessor<boolean>;
  setOpen: (open: boolean) => void;
  id: string;
  size: Accessor<MenuSize | undefined>;
  disabled: Accessor<boolean>;
  /** 非受控搜索框的查询。弹层关掉就卸载,`clearOnClose={false}` 时靠它保留。 */
  query: { value?: string };
  /** 每次请求开合加一,弹层行为随之 `update`(见 `createMenuRoot`)。 */
  sync?: Accessor<number>;
}

/** 行所在的列表:弹层或常驻面板。 */
export interface MenuListContextValue {
  menu: Menu;
  multiple: Accessor<boolean>;
  size: Accessor<MenuSize | undefined>;
  /** 弹层的打开状态;常驻面板没有。 */
  open?: Accessor<boolean>;
  query: { value?: string };
}

export const MenuContext = createContext<MenuContextValue>();
const MenuListContext = createContext<MenuListContextValue>();

export function useMenu(): MenuContextValue {
  const menu = useContext(MenuContext);
  if (!menu) throw new Error("菜单的触发器和弹层要放在菜单根组件里");
  return menu;
}

export function useMenuList(): MenuListContextValue {
  const list = useContext(MenuListContext);
  if (!list) throw new Error("菜单行、搜索框和子菜单要放在菜单面板里");
  return list;
}

/** 搜索带要排在列表的几块背景之前:它交给 `MenuScope` 摆放。 */
const MenuBandContext = createContext<Setter<JSX.Element>>();

/** 把搜索带放到所在列表最前面;调用处自己不再渲染它。 */
export function createMenuBand(node: JSX.Element): void {
  const setBand = useContext(MenuBandContext);
  if (!setBand) return;
  setBand(() => node);
  onCleanup(() => setBand((current) => (current === node ? undefined : current)));
}

/** 列表的内容:搜索带、几块背景(由行为摆放)、各行。 */
function MenuLayers(props: {
  multiple: boolean;
  focusRing: boolean | undefined;
  band: Accessor<JSX.Element>;
  children?: JSX.Element;
}): JSX.Element {
  // 先解析行:里面的搜索带要在插入之前登记好。
  const rows = children(() => props.children);
  return (
    <>
      {props.band()}
      <Show when={props.multiple} fallback={<div data-part="indicator" aria-hidden="true" />}>
        <div data-part="merge-layer" aria-hidden="true" />
      </Show>
      <div data-part="highlight" aria-hidden="true" />
      <Show when={props.focusRing}>
        <div data-part="focus-ring" aria-hidden="true" />
      </Show>
      {rows()}
    </>
  );
}

/** 渲染列表的内容,向行提供所在列表,向后代提供面板的表面级别。 */
export function MenuScope(props: {
  list: MenuListContextValue;
  /** 渲染在行间移动的焦点环。 */
  focusRing?: boolean | undefined;
  children?: JSX.Element;
}): JSX.Element {
  const substrate = useContext(SurfaceContext);
  const [band, setBand] = createSignal<JSX.Element>();
  return (
    <MenuListContext.Provider value={props.list}>
      <MenuBandContext.Provider value={setBand}>
        <SurfaceContext.Provider value={() => menuSurface(substrate())}>
          <MenuLayers multiple={props.list.multiple()} focusRing={props.focusRing} band={band}>
            {props.children}
          </MenuLayers>
        </SurfaceContext.Provider>
      </MenuBandContext.Provider>
    </MenuListContext.Provider>
  );
}

export interface MenuRootProps {
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  size?: MenuSize;
  disabled?: boolean;
}

/** 弹出式组件(右键菜单、select、combobox 等)的根状态。`props` 原样传组件的 props,保持响应式。 */
export function createMenuRoot(menu: Menu, props: MenuRootProps): MenuContextValue {
  const [open, set] = createControllable(
    () => props.open,
    props.defaultOpen ?? false,
    (next) => props.onOpenChange?.(next),
  );
  // 受控方不接受请求时没有任何状态变化,行为要收到一次 `update` 才能还原自己改过的状态。
  const [sync, setSync] = createSignal(0);
  return {
    menu,
    open,
    setOpen: (next) =>
      batch(() => {
        set(next);
        setSync((count) => count + 1);
      }),
    sync,
    id: createUniqueId(),
    size: () => props.size,
    disabled: () => props.disabled ?? false,
    query: {},
  };
}

/** 弹层退场期间沿用打开时的值:清空查询、换了值都不让正在淡出的内容跟着变。 */
export function createHeldWhileClosed<T extends {}>(value: Accessor<T>, open: Accessor<boolean>): Accessor<T> {
  return createMemo<T | undefined>((held) => (open() || held === undefined ? value() : held)) as Accessor<T>;
}

export interface MenuPopupBinding extends BehaviorBinding<HTMLElement, MenuPopupHandle> {
  mounted: Accessor<boolean>;
}

export type MenuPopupExtraOptions = Omit<MenuPopupOptions, "menu" | "open" | "onOpenChange" | "onExitComplete">;

/** 弹层的行为和挂载状态,交给 `<MenuPopup>`。 */
export function createMenuPopup(
  context: MenuContextValue,
  options: Accessor<MenuPopupExtraOptions>,
  behavior: BehaviorFactory<HTMLElement, MenuPopupOptions, MenuPopupHandle> = menuPopupBehavior,
): MenuPopupBinding {
  const { mounted, release } = createHeld(context.open);
  const { ref, handle } = createBehavior(behavior, () => {
    context.sync?.();
    return {
      ...options(),
      menu: context.menu,
      open: context.open(),
      onOpenChange: context.setOpen,
      onExitComplete: release,
    };
  });
  return { mounted, ref, handle };
}

export type MenuPopupProps = JSX.HTMLAttributes<HTMLDivElement> & {
  popup: MenuPopupBinding;
  /** 弹层元素的属性,来自各组件的属性函数。 */
  attrs: Attrs;
  sub?: boolean | undefined;
  multiple?: boolean | undefined;
  /** 渲染在行间移动的焦点环。 */
  focusRing?: boolean | undefined;
};

export function MenuPopup(props: MenuPopupProps): JSX.Element {
  const context = useMenu();
  const [local, rest] = splitProps(props, ["popup", "attrs", "sub", "multiple", "focusRing", "class", "children"]);
  const list: MenuListContextValue = {
    menu: context.menu,
    multiple: () => local.multiple ?? false,
    size: context.size,
    open: context.open,
    query: context.query,
  };
  return (
    <Show when={local.popup.mounted()}>
      <Portal>
        <Show when={!local.sub}>
          <div {...domAttrs(menuShieldAttrs())} />
        </Show>
        <div {...domAttrs(menuPositionerAttrs({ sub: local.sub }))} ref={local.popup.ref}>
          <div {...rest} {...domAttrs(local.attrs)} class={cx(local.attrs.class, local.class)}>
            <div data-part="viewport">
              <div data-part="list">
                <MenuScope list={list} focusRing={local.focusRing}>
                  {local.children}
                </MenuScope>
              </div>
            </div>
            <div data-part="scrollbar" aria-hidden="true">
              <div data-part="thumb" />
            </div>
          </div>
        </div>
      </Portal>
    </Show>
  );
}

export interface MenuNativeProps {
  /** 当前选中的值;单选最多一个。 */
  values: readonly string[];
  multiple?: boolean | undefined;
  name: string | undefined;
  required: boolean;
  disabled: boolean;
  focusTarget: () => HTMLElement | null;
  onValuesChange: (values: string[]) => void;
  onReset: () => void;
}

/** select、combobox 参与原生表单与校验的隐藏控件。 */
export function MenuNative(props: MenuNativeProps): JSX.Element {
  const options = () => ({ focusTarget: props.focusTarget, onReset: props.onReset });
  const behavior = createBehavior(menuFormBehavior, options);
  // 单选没选时停在空值项上,多选只有选中的项。
  const values = createMemo(() => (props.multiple || props.values.length ? props.values : [""]));
  let element!: HTMLSelectElement;
  /** 选项渲染出来后对齐选中状态,再让行为记下它(原生 reset 不改当前值)。 */
  const apply = () => {
    const picked = values();
    for (const option of element.options) {
      if (picked.includes(option.value)) option.selected = true;
      else if (element.multiple) option.selected = false;
    }
    behavior.handle()?.update(untrack(options));
  };
  const control = (
    <select
      {...domAttrs(menuNativeAttrs())}
      ref={mergeRefs(behavior.ref, (node: HTMLSelectElement) => (element = node))}
      name={props.name}
      required={props.required}
      multiple={props.multiple}
      disabled={props.disabled}
      onChange={(event) => {
        props.onValuesChange(Array.from(event.currentTarget.selectedOptions, (option) => option.value).filter(Boolean));
        // 父级没接受新值时退回去。
        apply();
      }}
    >
      <Show when={!props.multiple}>
        <option value="" />
      </Show>
      <For each={props.values}>{(value) => <option value={value} />}</For>
    </select>
  );
  createEffect(apply);
  return control;
}

export type MenuRowProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "onSelect"> & {
  /** 行元素的属性,来自 `menuItemAttrs` 一类。 */
  row: Attrs;
  behaviorRef: (node: HTMLDivElement) => void;
  label: string;
  icon?: JSX.Element;
  leading?: JSX.Element;
};

/** 行的共同结构;`children` 接在文字后面(勾、快捷键、箭头)。 */
export function MenuRow(props: MenuRowProps): JSX.Element {
  const [local, rest] = splitProps(props, ["row", "behaviorRef", "label", "icon", "leading", "class", "ref", "children"]);
  const leading = children(() => local.leading);
  const icon = children(() => local.icon);
  return (
    <div
      {...rest}
      {...domAttrs(local.row)}
      class={local.class}
      ref={mergeRefs(local.behaviorRef, local.ref)}
    >
      <Show when={leading()}>
        <span data-part="leading">{leading()}</span>
      </Show>
      <Show when={icon()}>
        <span data-part="icon" aria-hidden="true">
          {icon()}
        </span>
      </Show>
      <span data-part="text">
        {/* 按 semibold 占宽,选中加粗时行宽不变。 */}
        <span aria-hidden="true">{local.label}</span>
        <span>{local.label}</span>
      </span>
      {local.children}
    </div>
  );
}

export type MenuItemProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "onSelect" | "children"> &
  MenuItemOptions &
  MenuItemBehaviorOptions & {
    icon?: JSX.Element;
    /** 图标前的控件(如拖动把手),点它不会激活行。 */
    leading?: JSX.Element;
    shortcut?: string | readonly string[] | undefined;
  };

export function MenuItem(props: MenuItemProps): JSX.Element {
  const list = useMenuList();
  const [local, rest] = splitProps(props, [
    "value",
    "label",
    "checked",
    "disabled",
    "destructive",
    "closeOnClick",
    "onSelect",
    "shortcut",
  ]);
  const behavior = createBehavior(menuItemBehavior, () => ({ onSelect: local.onSelect }));
  return (
    <MenuRow
      {...rest}
      label={local.label}
      behaviorRef={behavior.ref}
      row={menuItemAttrs({
        value: local.value,
        label: local.label,
        checked: local.checked,
        disabled: local.disabled,
        destructive: local.destructive,
        closeOnClick: local.closeOnClick,
        multiple: list.multiple(),
      })}
    >
      <Show when={local.checked !== undefined}>
        <span data-part="check" aria-hidden="true">
          <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <path d={menuCheckPath} pathLength="1" />
          </svg>
        </span>
      </Show>
      <Show when={local.shortcut}>
        {(keys) => <KbdGroup data-part="shortcut" aria-hidden="true" keys={keys()} />}
      </Show>
    </MenuRow>
  );
}
