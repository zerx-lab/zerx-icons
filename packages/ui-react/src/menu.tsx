/**
 * 菜单类组件(dropdown、context-menu、select、combobox 等)共用的 React 部件:
 * 根状态、弹层、行、子菜单、搜索框。事件与动画都在 core 的行为里。
 */
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/menu.css";
import { cx } from "@zerx-ui/core/attrs";
import { chevronRight, search } from "@zerx-ui/core/glyphs";
import {
  createMenu,
  menuCheckPath,
  menuEmptyAttrs,
  menuItemAttrs,
  menuItemBehavior,
  menuLabelAttrs,
  menuPopupAttrs,
  menuPopupBehavior,
  menuPositionerAttrs,
  menuSearchAttrs,
  menuSearchBehavior,
  menuSearchInputAttrs,
  menuSeparatorAttrs,
  menuShieldAttrs,
  menuSubTriggerAttrs,
  menuSubTriggerBehavior,
  menuSurface,
  type Menu,
  type MenuItemBehaviorOptions,
  type MenuItemOptions,
  type MenuPopupAttrsOptions,
  type MenuPopupOptions,
  type MenuSize,
} from "@zerx-ui/core/menu";
import type { Attrs } from "@zerx-ui/core/attrs";
import type { BehaviorFactory } from "@zerx-ui/core/behavior";
import {
  Children,
  createContext,
  isValidElement,
  useCallback,
  useContext,
  useId,
  useLayoutEffect,
  useMemo,
  useReducer,
  useRef,
  useState,
  type ComponentPropsWithRef,
  type ReactNode,
  type RefObject,
} from "react";
import { Portal, reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import { KbdGroup } from "./kbd.tsx";
import { SurfaceContext } from "./surface.ts";

/** 一个弹出菜单(根或子菜单)的状态。 */
export interface MenuRootValue {
  menu: Menu;
  open: boolean;
  setOpen: (open: boolean) => void;
  id: string;
  size: MenuSize | undefined;
  disabled: boolean;
  /** 非受控的搜索词存在这里:弹层卸载后它还在(`clearOnClose={false}`)。 */
  query: RefObject<string | undefined>;
}

export const MenuContext = createContext<MenuRootValue | null>(null);

export function useMenuRoot(): MenuRootValue {
  const context = useContext(MenuContext);
  if (!context) throw new Error("菜单的触发器和弹层要放在菜单根组件里");
  return context;
}

export function useCreateMenuRoot({
  parent,
  open,
  defaultOpen = false,
  onOpenChange,
  size,
  disabled = false,
}: {
  parent?: Menu;
  open?: boolean | undefined;
  defaultOpen?: boolean | undefined;
  onOpenChange?: ((open: boolean) => void) | undefined;
  size?: MenuSize | undefined;
  disabled?: boolean | undefined;
}): MenuRootValue {
  const [menu] = useState(() => createMenu(parent));
  const [current, set] = useControllable(open, defaultOpen, onOpenChange);
  // 受控方不接受请求时也要重新渲染一次,行为才能把自己改过的状态还原。
  const [, resync] = useReducer((count: number) => count + 1, 0);
  const setOpen = useCallback(
    (next: boolean) => {
      set(next);
      resync();
    },
    [set],
  );
  const id = useId();
  const query = useRef<string>(undefined);
  return { menu, open: current, setOpen, id, size, disabled, query };
}

/** 弹层退场期间沿用打开时的值:清空查询、换了值都不让正在淡出的内容跟着变。 */
export function useHeldWhileClosed<T>(value: T, open: boolean): T {
  const held = useRef(value);
  if (open) held.current = value;
  return held.current;
}

/** 行所在的面板。 */
export interface MenuListValue {
  menu: Menu;
  multiple: boolean;
  size: MenuSize | undefined;
  /** 弹层的打开状态;常驻面板没有。 */
  open: boolean | undefined;
}

export const MenuListContext = createContext<MenuListValue | null>(null);

export function useMenuList(): MenuListValue {
  const context = useContext(MenuListContext);
  if (!context) throw new Error("菜单的行要放在菜单面板里");
  return context;
}

/** 面板的内容:搜索框、高亮等底层、各行。弹层和常驻面板共用。 */
export function MenuList({
  menu,
  multiple,
  size,
  open,
  substrate,
  focusRing = false,
  children,
}: MenuListValue & { substrate: number; focusRing?: boolean; children?: ReactNode }): ReactNode {
  const value = useMemo(() => ({ menu, multiple, size, open }), [menu, multiple, size, open]);
  const nodes = Children.toArray(children);
  // 搜索框排在底层之前。
  const first = nodes[0];
  const band = isValidElement(first) && first.type === MenuSearch;
  return (
    <MenuListContext value={value}>
      <SurfaceContext value={menuSurface(substrate)}>
        {band && first}
        <div
          key={multiple ? "merge" : "indicator"}
          data-part={multiple ? "merge-layer" : "indicator"}
          aria-hidden="true"
        />
        <div data-part="highlight" aria-hidden="true" />
        {focusRing && <div data-part="focus-ring" aria-hidden="true" />}
        {band ? nodes.slice(1) : nodes}
      </SurfaceContext>
    </MenuListContext>
  );
}

/** 弹层行为里由使用者决定的部分。 */
export type MenuPopupConfig = Omit<MenuPopupOptions, "menu" | "open" | "onOpenChange" | "onExitComplete">;

export interface MenuPopupProps extends ComponentPropsWithRef<"div"> {
  menu: Menu;
  id: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  size: MenuSize | undefined;
  config: MenuPopupConfig;
  /** 面板属性,默认 `menuPopupAttrs`(select、combobox 等换掉角色与类名)。 */
  popupAttrs?: (options: MenuPopupAttrsOptions) => Attrs;
  /** 弹层行为,默认 `menuPopupBehavior`;要是稳定的函数。 */
  behavior?: BehaviorFactory<HTMLElement, MenuPopupOptions>;
  /** 渲染在行间移动的焦点环。 */
  focusRing?: boolean;
}

/** 弹层:打开时挂进 portal,关闭后留到退场播完。属性和 `ref` 落在面板上。 */
export function MenuPopup({
  menu,
  id,
  open,
  onOpenChange,
  size,
  config,
  popupAttrs = menuPopupAttrs,
  behavior = menuPopupBehavior,
  focusRing,
  className,
  children,
  ...props
}: MenuPopupProps): ReactNode {
  const substrate = useContext(SurfaceContext);
  const [held, setHeld] = useState(open);
  if (open && !held) setHeld(true);
  const [behaviorRef] = useBehavior(behavior, {
    ...config,
    menu,
    open,
    onOpenChange,
    onExitComplete: () => setHeld(false),
  });
  if (!open && !held) return null;

  const sub = menu.parent !== null;
  const attrs = reactProps(popupAttrs({ id, sub, size, substrate }));
  return (
    <Portal>
      {/* 遮挡层必须紧挨在定位层前面。 */}
      {!sub && <div {...reactProps(menuShieldAttrs())} />}
      <div {...reactProps(menuPositionerAttrs({ sub }))} ref={behaviorRef}>
        <div {...props} {...attrs} className={cx(attrs.className, className)}>
          <div data-part="viewport">
            <div data-part="list">
              <MenuList
                menu={menu}
                multiple={config.multiple === true}
                size={size}
                open={open}
                substrate={substrate}
                focusRing={focusRing}
              >
                {children}
              </MenuList>
            </div>
          </div>
          <div data-part="scrollbar" aria-hidden="true">
            <div data-part="thumb" />
          </div>
        </div>
      </div>
    </Portal>
  );
}

export interface MenuRowProps extends Omit<ComponentPropsWithRef<"div">, "children"> {
  label: string;
  icon?: ReactNode;
  leading?: ReactNode;
  /** 给了(哪怕是 `false`)就画勾的位置。 */
  checked?: boolean | undefined;
  shortcut?: string | readonly string[] | undefined;
  chevron?: boolean;
}

/** 行的标记;角色、状态属性和行为由调用方给。 */
export function MenuRow({ label, icon, leading, checked, shortcut, chevron, ...props }: MenuRowProps): ReactNode {
  return (
    <div {...props}>
      {Boolean(leading) && <span data-part="leading">{leading}</span>}
      {Boolean(icon) && (
        <span data-part="icon" aria-hidden="true">
          {icon}
        </span>
      )}
      <span data-part="text">
        {/* 按 semibold 占宽,改字重时行宽不动。 */}
        <span aria-hidden="true">{label}</span>
        <span>{label}</span>
      </span>
      {checked !== undefined && (
        <span data-part="check" aria-hidden="true">
          <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            strokeLinecap="round"
            strokeLinejoin="round"
          >
            <path d={menuCheckPath} pathLength="1" />
          </svg>
        </span>
      )}
      {shortcut !== undefined && shortcut.length > 0 && (
        <KbdGroup keys={shortcut} data-part="shortcut" aria-hidden="true" />
      )}
      {chevron && (
        <span data-part="chevron" aria-hidden="true">
          <Icon glyph={chevronRight} />
        </span>
      )}
    </div>
  );
}

export interface MenuItemProps
  extends Omit<ComponentPropsWithRef<"div">, "children" | "onSelect">,
    MenuItemOptions,
    MenuItemBehaviorOptions {
  icon?: ReactNode;
  leading?: ReactNode;
  shortcut?: string | readonly string[];
}

export function MenuItem({
  value,
  label,
  checked,
  disabled,
  destructive,
  closeOnClick,
  onSelect,
  ref,
  ...props
}: MenuItemProps): ReactNode {
  const { multiple } = useMenuList();
  const attrs = reactProps(
    menuItemAttrs({ value, label, checked, disabled, destructive, closeOnClick, multiple }),
  );
  const [behaviorRef] = useBehavior(menuItemBehavior, { onSelect });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  return <MenuRow {...props} {...attrs} label={label} checked={checked} ref={rootRef} />;
}

export interface MenuSubProps {
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  children?: ReactNode;
}

export function MenuSub({ open, defaultOpen, onOpenChange, children }: MenuSubProps): ReactNode {
  const list = useMenuList();
  const root = useCreateMenuRoot({ parent: list.menu, open, defaultOpen, onOpenChange, size: list.size });
  return <MenuContext value={root}>{children}</MenuContext>;
}

export interface MenuSubTriggerProps extends Omit<ComponentPropsWithRef<"div">, "children"> {
  value: string;
  label: string;
  icon?: ReactNode;
  disabled?: boolean;
}

export function MenuSubTrigger({ value, label, disabled, ref, ...props }: MenuSubTriggerProps): ReactNode {
  const { menu, open, setOpen, id } = useMenuRoot();
  const attrs = reactProps(menuSubTriggerAttrs({ id, open, value, label, disabled }));
  const [behaviorRef] = useBehavior(menuSubTriggerBehavior, { menu, open, disabled, onOpenChange: setOpen });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  return <MenuRow {...props} {...attrs} label={label} chevron ref={rootRef} />;
}

export interface MenuSubContentProps extends ComponentPropsWithRef<"div"> {
  multiple?: boolean;
  sideOffset?: number;
  alignOffset?: number;
  width?: number;
}

export function MenuSubContent({ multiple, sideOffset, alignOffset, width, ...props }: MenuSubContentProps): ReactNode {
  const root = useMenuRoot();
  // 子菜单的节点要排在父弹层后面:和父弹层同一次提交挂载时晚一步。
  const [ready, setReady] = useState(false);
  useLayoutEffect(() => setReady(true), []);
  if (!ready) return null;
  return (
    <MenuPopup
      {...props}
      menu={root.menu}
      id={root.id}
      open={root.open}
      onOpenChange={root.setOpen}
      size={root.size}
      config={{ multiple, sideOffset, alignOffset, width }}
    />
  );
}

export interface MenuSearchProps
  extends Omit<ComponentPropsWithRef<"div">, "defaultValue" | "placeholder" | "autoFocus" | "children"> {
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  placeholder?: string;
  autoFocus?: boolean;
  clearOnClose?: boolean;
}

export function MenuSearch({
  value,
  defaultValue = "",
  onValueChange,
  placeholder = "Search…",
  autoFocus,
  clearOnClose,
  ref,
  ...props
}: MenuSearchProps): ReactNode {
  const { open } = useMenuList();
  const kept = useContext(MenuContext)?.query;
  const [query, setQuery] = useControllable(value, kept?.current ?? defaultValue, (next) => {
    if (kept) kept.current = next;
    onValueChange?.(next);
  });
  const [behaviorRef] = useBehavior(menuSearchBehavior, { open, value: query, clearOnClose, onValueChange: setQuery });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  return (
    <div {...props} {...reactProps(menuSearchAttrs())} ref={rootRef}>
      <Icon glyph={search} />
      <input
        type="text"
        {...reactProps(menuSearchInputAttrs({ placeholder, autoFocus }))}
        value={query}
        placeholder={placeholder}
        onChange={(event) => setQuery(event.target.value)}
        autoComplete="off"
        autoCorrect="off"
        autoCapitalize="off"
        spellCheck={false}
      />
    </div>
  );
}

export type MenuEmptyProps = ComponentPropsWithRef<"div">;

export function MenuEmpty(props: MenuEmptyProps): ReactNode {
  return <div {...props} {...reactProps(menuEmptyAttrs())} />;
}

export type MenuLabelProps = ComponentPropsWithRef<"div">;

export function MenuLabel(props: MenuLabelProps): ReactNode {
  return <div {...props} {...reactProps(menuLabelAttrs())} />;
}

export type MenuSeparatorProps = ComponentPropsWithRef<"div">;

export function MenuSeparator(props: MenuSeparatorProps): ReactNode {
  return <div {...props} {...reactProps(menuSeparatorAttrs())} />;
}
