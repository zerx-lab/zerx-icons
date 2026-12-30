import { cx } from "@zerx-ui/core/attrs";
import { chevronRight, sidebar as panelIcon } from "@zerx-ui/core/glyphs";
import {
  SIDEBAR_BREAKPOINT,
  SIDEBAR_WIDTH,
  SIDEBAR_WIDTH_MOBILE,
  sidebarAttrs,
  sidebarBehavior,
  sidebarCollapseBehavior,
  sidebarContentBehavior,
  sidebarDot,
  sidebarDrawerAttrs,
  sidebarDrawerBehavior,
  sidebarMenuBehavior,
  sidebarMenuButtonAttrs,
  sidebarMenuSubButtonAttrs,
  sidebarPart,
  sidebarPeekEdgeAttrs,
  sidebarProviderBehavior,
  sidebarProviderVars,
  sidebarRailAttrs,
  sidebarShortcut,
  sidebarSubBehavior,
  sidebarSurface,
  sidebarTriggerAttrs,
  sidebarTriggerLabel,
  writeSidebarCookie,
  type SidebarCollapsible,
  type SidebarDot,
  type SidebarPeek,
  type SidebarSide,
  type SidebarSize,
  type SidebarStatus,
  type SidebarVariant,
} from "@zerx-ui/core/sidebar";
import {
  children,
  createComputed,
  createContext,
  createMemo,
  createRenderEffect,
  createSignal,
  createUniqueId,
  mergeProps,
  Show,
  splitProps,
  untrack,
  useContext,
  type Accessor,
  type JSX,
} from "solid-js";
import { Dynamic } from "solid-js/web";
import {
  callHandler,
  createBehavior,
  createControllable,
  createHeld,
  createTextValue,
  domAttrs,
  mergeRefs,
  Portal,
  SurfaceContext,
  type SlotProps,
} from "./adapter.ts";
import { Button, type ButtonProps } from "./button.tsx";
import { Icon } from "./icon.tsx";
import { KbdGroup } from "./kbd.tsx";
import { Tooltip, TooltipGroup } from "./tooltip.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/sidebar.css";

export type {
  SidebarCollapsible,
  SidebarDot,
  SidebarPeek,
  SidebarSide,
  SidebarSize,
  SidebarStatus,
  SidebarVariant,
} from "@zerx-ui/core/sidebar";

/** 读属性时取当前值,所以不要解构。 */
export interface SidebarContextValue {
  readonly state: "expanded" | "collapsed";
  readonly open: boolean;
  setOpen: (open: boolean | ((previous: boolean) => boolean)) => void;
  readonly openMobile: boolean;
  setOpenMobile: (open: boolean | ((previous: boolean) => boolean)) => void;
  readonly isMobile: boolean;
  toggleSidebar: () => void;
  readonly isPeeking: boolean;
  readonly width: string;
  readonly side: SidebarSide;
  readonly shortcut: string | null;
  readonly peek: SidebarPeek;
}

interface InternalValue extends SidebarContextValue {
  readonly widthMobile: string;
  readonly dragging: boolean;
  setDragging: (dragging: boolean) => void;
  resize: (width: number) => void;
  setSide: (side: SidebarSide) => void;
  root: () => HTMLDivElement | null;
}

const SidebarContext = createContext<InternalValue>();

function useInternal(): InternalValue {
  const context = useContext(SidebarContext);
  if (!context) throw new Error("Sidebar 的部件和 useSidebar() 要放在 <SidebarProvider> 里");
  return context;
}

export function useSidebar(): SidebarContextValue {
  return useInternal();
}

/** 把宽度变量并进使用者的 `style`。 */
function withVars(
  vars: Record<`--${string}`, string>,
  style: JSX.CSSProperties | string | undefined,
): JSX.CSSProperties | string {
  if (typeof style !== "string") return { ...vars, ...style };
  return `${Object.entries(vars)
    .map(([name, value]) => `${name}:${value}`)
    .join(";")};${style}`;
}

export type SidebarProviderProps = JSX.HTMLAttributes<HTMLDivElement> & {
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  persist?: boolean;
  peek?: SidebarPeek;
  shortcut?: string | null;
  mobileBreakpoint?: number;
  width?: string;
  widthMobile?: string;
};

export function SidebarProvider(props: SidebarProviderProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "open",
    "defaultOpen",
    "onOpenChange",
    "persist",
    "peek",
    "shortcut",
    "mobileBreakpoint",
    "width",
    "widthMobile",
    "class",
    "style",
    "children",
    "ref",
  ]);
  const [open, setOpenValue] = createControllable(
    () => local.open,
    local.defaultOpen ?? true,
    (next) => {
      if (local.persist ?? true) writeSidebarCookie(next);
      local.onOpenChange?.(next);
    },
  );
  const setOpen: SidebarContextValue["setOpen"] = (next) =>
    setOpenValue(typeof next === "function" ? next(untrack(open)) : next);
  const [openMobile, setOpenMobile] = createSignal(false);
  const [isMobile, setMobile] = createSignal(false);
  const [peeking, setPeeking] = createSignal(false);
  const [dragging, setDragging] = createSignal(false);
  const [side, setSide] = createSignal<SidebarSide>("left");
  // 拖出来的宽度盖过 `width`,直到 `width` 变了。
  const [dragged, setDragged] = createSignal<{ base: string; width: string }>();
  const baseWidth = () => local.width ?? SIDEBAR_WIDTH;
  const width = () => {
    const current = dragged();
    return current?.base === baseWidth() ? current.width : baseWidth();
  };
  const widthMobile = () => local.widthMobile ?? SIDEBAR_WIDTH_MOBILE;
  const peek = () => local.peek ?? "none";
  const isPeeking = createMemo(() => peeking() && !open() && !isMobile() && peek() !== "none");
  const shortcut = () => sidebarShortcut(side(), local.shortcut);
  const toggleSidebar = () => {
    if (untrack(isMobile)) setOpenMobile((value) => !value);
    else setOpen((value) => !value);
  };

  let root: HTMLDivElement | null = null;
  const behavior = createBehavior(sidebarProviderBehavior, () => ({
    open: open(),
    shortcut: shortcut(),
    peek: peek(),
    peeking: isPeeking(),
    dragging: dragging(),
    breakpoint: local.mobileBreakpoint ?? SIDEBAR_BREAKPOINT,
    onToggle: toggleSidebar,
    onPeekingChange: setPeeking,
    onMobileChange: setMobile,
  }));
  const context: InternalValue = {
    get state() {
      return open() ? "expanded" : "collapsed";
    },
    get open() {
      return open();
    },
    setOpen,
    get openMobile() {
      return openMobile();
    },
    setOpenMobile,
    get isMobile() {
      return isMobile();
    },
    toggleSidebar,
    get isPeeking() {
      return isPeeking();
    },
    get width() {
      return width();
    },
    get side() {
      return side();
    },
    get shortcut() {
      return shortcut();
    },
    get peek() {
      return peek();
    },
    get widthMobile() {
      return widthMobile();
    },
    get dragging() {
      return dragging();
    },
    setDragging,
    resize: (next) => setDragged({ base: untrack(baseWidth), width: `${next}px` }),
    setSide,
    root: () => root,
  };

  return (
    <SidebarContext.Provider value={context}>
      <div
        {...rest}
        {...domAttrs(sidebarPart("provider"))}
        class={cx("zx-sidebar", local.class)}
        style={withVars(sidebarProviderVars(width(), widthMobile()), local.style)}
        ref={mergeRefs((node: HTMLDivElement) => {
          root = node;
          behavior.ref(node);
        }, local.ref)}
      >
        {local.children}
      </div>
    </SidebarContext.Provider>
  );
}

export type SidebarProps = JSX.HTMLAttributes<HTMLDivElement> & {
  side?: SidebarSide;
  variant?: SidebarVariant;
  collapsible?: SidebarCollapsible;
  rail?: boolean;
  railTooltipOpen?: boolean;
  bordered?: boolean;
};

export function Sidebar(props: SidebarProps): JSX.Element {
  const context = useInternal();
  createRenderEffect(() => context.setSide(props.side ?? "left"));
  // 跨过断点时先让桌面列淡出,再换成抽屉。
  const [gone, setGone] = createSignal(false);
  const [returned, setReturned] = createSignal(false);
  createComputed(() => {
    if (context.isMobile || !gone()) return;
    setGone(false);
    setReturned(true);
  });
  const mode = createMemo(() => {
    if (props.collapsible === "none") return "static";
    return context.isMobile && gone() ? "drawer" : "column";
  });
  return (
    <Show when={mode()} keyed>
      {(current) => {
        if (current === "static") return <StaticSidebar {...props} />;
        if (current === "drawer") return <DrawerSidebar {...props} />;
        return <ColumnSidebar {...props} appear={returned()} onDissolved={() => setGone(true)} />;
      }}
    </Show>
  );
}

/** 列与浮层里的面板;卡片外观时抬高表面级别。 */
function Panel(props: { raised: boolean; children?: JSX.Element }): JSX.Element {
  const substrate = useContext(SurfaceContext);
  const level = () => sidebarSurface(substrate());
  return (
    <div data-part="panel" data-sidebar="panel">
      <div {...domAttrs(sidebarPart("card"))} data-surface={level()}>
        <SurfaceContext.Provider value={() => (props.raised ? level() : substrate())}>
          {props.children}
        </SurfaceContext.Provider>
      </div>
    </div>
  );
}

const SIDEBAR_KEYS = ["side", "variant", "collapsible", "rail", "railTooltipOpen", "bordered", "class", "children"] as const;

function StaticSidebar(props: SidebarProps): JSX.Element {
  const [local, rest] = splitProps(props, SIDEBAR_KEYS);
  return (
    <div
      {...rest}
      {...domAttrs(
        sidebarAttrs({
          side: local.side,
          variant: local.variant,
          collapsible: local.collapsible,
          bordered: local.bordered,
        }),
      )}
      class={cx("zx-sidebar", local.class)}
    >
      <div data-part="clip">
        <Panel raised={local.variant === "floating"}>{local.children}</Panel>
      </div>
    </div>
  );
}

function ColumnSidebar(props: SidebarProps & { appear: boolean; onDissolved: () => void }): JSX.Element {
  const context = useInternal();
  const [local, rest] = splitProps(props, [...SIDEBAR_KEYS, "appear", "onDissolved", "ref"]);
  const side = () => local.side ?? "left";
  const behavior = createBehavior(sidebarBehavior, () => ({
    open: context.open,
    side: side(),
    peeking: context.isPeeking,
    mobile: context.isMobile,
    appear: local.appear,
    width: context.width,
    onOpenChange: context.setOpen,
    onResize: context.resize,
    onDraggingChange: context.setDragging,
    onDissolved: local.onDissolved,
  }));

  return (
    <div
      {...rest}
      {...domAttrs(
        sidebarAttrs({
          side: side(),
          variant: local.variant,
          collapsible: local.collapsible,
          bordered: local.bordered,
          open: context.open,
        }),
      )}
      class={cx("zx-sidebar", local.class)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <div data-part="clip">
        <Panel raised={local.variant === "floating" || context.isPeeking}>{local.children}</Panel>
        <Show when={local.rail ?? true}>
          <SidebarRail tooltipOpen={local.railTooltipOpen} />
        </Show>
      </div>
      <Show when={context.peek !== "none"}>
        <button {...domAttrs(sidebarPeekEdgeAttrs({ peeking: context.isPeeking }))} />
      </Show>
    </div>
  );
}

function DrawerSidebar(props: SidebarProps): JSX.Element {
  const context = useInternal();
  const { mounted, release } = createHeld(() => context.openMobile);
  return (
    <Show when={mounted()}>
      <Portal>
        <Drawer {...props} onExitComplete={release} />
      </Portal>
    </Show>
  );
}

function Drawer(props: SidebarProps & { onExitComplete: () => void }): JSX.Element {
  const context = useInternal();
  const substrate = useContext(SurfaceContext);
  const [local, rest] = splitProps(props, [...SIDEBAR_KEYS, "onExitComplete", "style", "ref"]);
  const side = () => local.side ?? "left";
  const behavior = createBehavior(sidebarDrawerBehavior, () => ({
    open: context.openMobile,
    side: side(),
    source: context.root,
    onOpenChange: context.setOpenMobile,
    onExitComplete: local.onExitComplete,
  }));
  return (
    <>
      <div {...domAttrs(sidebarPart("scrim"))} aria-hidden="true" />
      <div
        {...rest}
        {...domAttrs(sidebarDrawerAttrs({ side: side(), substrate: substrate() }))}
        class={cx("zx-sidebar", local.class)}
        style={withVars(sidebarProviderVars(context.width, context.widthMobile), local.style)}
        ref={mergeRefs(behavior.ref, local.ref)}
      >
        <SurfaceContext.Provider value={() => sidebarSurface(substrate(), true)}>
          {local.children}
        </SurfaceContext.Provider>
      </div>
    </>
  );
}

export type SidebarTriggerProps = Omit<ButtonProps, "size" | "variant" | "label"> & { size?: "icon" | "icon-compact" };

export function SidebarTrigger(props: SidebarTriggerProps): JSX.Element {
  const context = useInternal();
  const [local, rest] = splitProps(props, ["size", "onClick", "class", "children"]);
  const handleClick: JSX.EventHandler<HTMLElement, MouseEvent> = (event) => {
    callHandler(local.onClick, event);
    if (!event.defaultPrevented) context.toggleSidebar();
  };
  return (
    <Tooltip
      content={sidebarTriggerLabel(context.isMobile ? context.openMobile : context.open)}
      // 快捷键关闭时仍显示这一侧的默认键。
      shortcut={context.shortcut ?? sidebarShortcut(context.side, undefined) ?? undefined}
      side="bottom"
    >
      <Button
        {...rest}
        {...domAttrs(sidebarTriggerAttrs({ side: context.side }))}
        variant="ghost"
        size={local.size ?? "icon"}
        label="Toggle Sidebar"
        class={cx("zx-sidebar-trigger", local.class)}
        onClick={handleClick}
      >
        {local.children ?? <Icon glyph={panelIcon} />}
      </Button>
    </Tooltip>
  );
}

export type SidebarRailProps = JSX.ButtonHTMLAttributes<HTMLButtonElement> & { tooltipOpen?: boolean };

export function SidebarRail(props: SidebarRailProps): JSX.Element {
  const context = useInternal();
  const [local, rest] = splitProps(props, ["tooltipOpen", "class"]);
  return (
    <Tooltip
      content={
        <span class="zx-sidebar-rail-tip">
          <span>
            <b>Drag</b> to resize
          </span>
          <span>
            <b>Click</b> to collapse
            <Show when={context.shortcut !== null}>
              <KbdGroup keys={[context.shortcut!]} tone="inverted" />
            </Show>
          </span>
        </span>
      }
      side={context.side === "left" ? "right" : "left"}
      sideOffset={8}
      followCursor="y"
      open={context.dragging ? false : local.tooltipOpen}
    >
      <button
        {...rest}
        {...domAttrs(sidebarRailAttrs({ lit: local.tooltipOpen === true }))}
        class={cx("zx-sidebar", local.class)}
      />
    </Tooltip>
  );
}

/** 只带属性和类名的部件。 */
function part(tag: "div" | "main", name: string, extra?: { role: "separator" }) {
  return function Part(props: JSX.HTMLAttributes<HTMLElement>): JSX.Element {
    const [local, rest] = splitProps(props, ["class"]);
    return (
      <Dynamic
        component={tag}
        {...rest}
        {...domAttrs(sidebarPart(name))}
        {...extra}
        class={cx("zx-sidebar", local.class)}
      />
    );
  };
}

export const SidebarInset = part("main", "inset");
export const SidebarHeader = part("div", "header");
export const SidebarFooter = part("div", "footer");
export const SidebarSeparator = part("div", "separator", { role: "separator" });
export const SidebarGroupContent = part("div", "group-content");

export type SidebarInputProps = Omit<JSX.InputHTMLAttributes<HTMLInputElement>, "value" | "children"> & {
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
};

export function SidebarInput(props: SidebarInputProps): JSX.Element {
  const [local, rest] = splitProps(props, ["value", "defaultValue", "onValueChange", "onInput", "class", "ref"]);
  const text = createTextValue(
    () => local.value,
    local.defaultValue,
    (next) => local.onValueChange?.(next),
  );
  return (
    <input
      {...rest}
      {...domAttrs(sidebarPart("input"))}
      class={cx("zx-sidebar", local.class)}
      value={text.initial}
      onInput={(event) => {
        callHandler(local.onInput, event);
        text.input(event.currentTarget.value);
      }}
      ref={mergeRefs(text.ref, local.ref)}
    />
  );
}

export type SidebarContentProps = JSX.HTMLAttributes<HTMLDivElement> & { viewportClass?: string };

export function SidebarContent(props: SidebarContentProps): JSX.Element {
  const [local, rest] = splitProps(props, ["viewportClass", "class", "children", "ref"]);
  const behavior = createBehavior(sidebarContentBehavior, () => undefined);
  return (
    <div
      {...rest}
      {...domAttrs(sidebarPart("content"))}
      class={cx("zx-sidebar", local.class)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <div data-part="viewport" data-zx-scroll-fade="y" class={local.viewportClass}>
        <div data-part="viewport-content">{local.children}</div>
      </div>
      <div data-part="scrollbar" aria-hidden="true">
        <div data-part="thumb" />
      </div>
    </div>
  );
}

interface GroupValue {
  collapsible: Accessor<boolean>;
  open: Accessor<boolean>;
  toggle: () => void;
  id: string;
  /** 标签与分区动作渲染出的节点,归进 `group-header`。 */
  headings: WeakSet<object>;
}

const GroupContext = createContext<GroupValue>();

export type SidebarGroupProps = JSX.HTMLAttributes<HTMLDivElement> & {
  collapsible?: boolean;
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
};

export function SidebarGroup(props: SidebarGroupProps): JSX.Element {
  const [open, setOpen] = createControllable(
    () => props.open,
    props.defaultOpen ?? true,
    (next) => props.onOpenChange?.(next),
  );
  const context: GroupValue = {
    collapsible: () => props.collapsible ?? false,
    open,
    toggle: () => setOpen(!untrack(open)),
    id: createUniqueId(),
    headings: new WeakSet(),
  };
  return (
    <GroupContext.Provider value={context}>
      <Group {...props} />
    </GroupContext.Provider>
  );
}

/** 子元素要在 `GroupContext` 里解析,所以单独一层。 */
function Group(props: SidebarGroupProps): JSX.Element {
  const group = useContext(GroupContext)!;
  const [local, rest] = splitProps(props, [
    "collapsible",
    "open",
    "defaultOpen",
    "onOpenChange",
    "class",
    "children",
  ]);
  const content = children(() => local.children);
  const header = createMemo(() => content.toArray().filter((node) => group.headings.has(node as object)));
  const body = createMemo(() => content.toArray().filter((node) => !group.headings.has(node as object)));
  return (
    <div
      {...rest}
      {...domAttrs(sidebarPart("group"))}
      class={cx("zx-sidebar", local.class)}
      data-collapsible={group.collapsible() ? "" : undefined}
      data-state={group.collapsible() && !group.open() ? "closed" : "open"}
    >
      <Show when={header().length > 0}>
        <div data-part="group-header">{header()}</div>
      </Show>
      <Show when={group.collapsible()} fallback={body()}>
        <GroupBody open={group.open()} id={group.id}>
          {body()}
        </GroupBody>
      </Show>
    </div>
  );
}

function GroupBody(props: { open: boolean; id: string; children: JSX.Element }): JSX.Element {
  const behavior = createBehavior(sidebarCollapseBehavior, () => ({ open: props.open }));
  return (
    <div {...domAttrs(sidebarPart("collapse"))} id={props.id} data-open={String(props.open)} ref={behavior.ref}>
      <div data-part="collapse-content">{props.children}</div>
    </div>
  );
}

/** 在 `SidebarGroup` 里时记下渲染出的节点。 */
function heading(render: () => JSX.Element): JSX.Element {
  const group = useContext(GroupContext);
  if (!group) return render();
  const resolved = children(render);
  return createMemo(() => {
    for (const node of resolved.toArray()) {
      if (typeof node === "object" && node !== null) group.headings.add(node);
    }
    return resolved();
  }) as unknown as JSX.Element;
}

/** 文字归到一个可截断的标签里,其余元素保持原样。 */
function createLabel(source: Accessor<JSX.Element>) {
  const resolved = children(source);
  const text = createMemo(() =>
    resolved
      .toArray()
      .filter((child) => typeof child === "string" || typeof child === "number")
      .join(""),
  );
  const elements = createMemo(() => resolved.toArray().filter((child) => typeof child === "object" && child !== null));
  return { text, elements };
}

export type SidebarGroupLabelProps = JSX.HTMLAttributes<HTMLElement> & {
  /** 把属性(含内容 `children`)交给这个函数返回的元素。 */
  asChild?: (props: SlotProps) => JSX.Element;
};

export function SidebarGroupLabel(props: SidebarGroupLabelProps): JSX.Element {
  const group = useContext(GroupContext);
  const collapsible = () => group?.collapsible() ?? false;
  const [local, rest] = splitProps(props, ["asChild", "class", "children", "onClick", "ref"]);
  const label = createLabel(() => local.children);
  const handleClick: JSX.EventHandler<HTMLElement, MouseEvent> = (event) => {
    callHandler(local.onClick, event);
    if (!event.defaultPrevented && collapsible()) group?.toggle();
  };
  const merged = mergeProps(rest, () => domAttrs(sidebarPart("group-label")), {
    get class() {
      return cx("zx-sidebar", local.class);
    },
    get "aria-expanded"() {
      return collapsible() ? String(group!.open()) : undefined;
    },
    get "aria-controls"() {
      return collapsible() ? group!.id : undefined;
    },
    onClick: handleClick,
    ref: local.ref,
    children: (
      <>
        <Show when={label.text() !== ""}>
          <span data-part="group-text">{label.text()}</span>
        </Show>
        {label.elements()}
        <Show when={collapsible()}>
          <span data-part="group-chevron" aria-hidden="true">
            <Icon glyph={chevronRight} />
          </span>
        </Show>
      </>
    ),
  });
  return heading(() =>
    local.asChild ? (
      local.asChild(merged as unknown as SlotProps)
    ) : (
      <Dynamic
        // 断言只为类型:两种标签的属性类型取并集后对不上展开进来的属性。
        component={(collapsible() ? "button" : "div") as "button"}
        {...(merged as unknown as JSX.ButtonHTMLAttributes<HTMLButtonElement>)}
        type={collapsible() ? "button" : undefined}
      />
    ),
  );
}

export type SidebarGroupActionProps = JSX.ButtonHTMLAttributes<HTMLButtonElement> & {
  label?: string;
  asChild?: (props: SlotProps) => JSX.Element;
};

/** 分区与行的 24px 动作按钮。有下拉菜单的不挂 tooltip。 */
function ActionButton(
  props: SidebarGroupActionProps & { name: "group-action" | "menu-action"; showOnHover?: boolean },
): JSX.Element {
  const [local, rest] = splitProps(props, ["name", "label", "asChild", "class", "onClick", "showOnHover", "ref"]);
  let element: HTMLButtonElement | undefined;
  const [shown, setShown] = createSignal(false);
  const handleClick: JSX.EventHandler<HTMLButtonElement, MouseEvent> = (event) => {
    event.stopPropagation();
    callHandler(local.onClick, event);
  };
  const merged = mergeProps(rest, () => domAttrs(sidebarPart(local.name)), {
    get "aria-label"() {
      return local.label ?? rest["aria-label"];
    },
    get class() {
      return cx("zx-sidebar", local.class);
    },
    get "data-show-on-hover"() {
      return local.showOnHover ? "" : undefined;
    },
    onClick: handleClick,
    ref: mergeRefs((node: HTMLButtonElement) => {
      element = node;
    }, local.ref),
  });
  const button = local.asChild ? local.asChild(merged as unknown as SlotProps) : (
    <button type="button" {...(merged as JSX.ButtonHTMLAttributes<HTMLButtonElement>)} />
  );
  return (
    <Show when={local.label !== undefined} fallback={button}>
      <Tooltip
        content={local.label}
        open={shown()}
        // 下拉触发器的属性是挂到节点上的,要打开时现查。
        onOpenChange={(next) => setShown(next && !element?.hasAttribute("aria-haspopup"))}
      >
        {button}
      </Tooltip>
    </Show>
  );
}

export function SidebarGroupAction(props: SidebarGroupActionProps): JSX.Element {
  return heading(() => <ActionButton {...props} name="group-action" />);
}

export function SidebarGroupActions(props: JSX.HTMLAttributes<HTMLDivElement>): JSX.Element {
  const [local, rest] = splitProps(props, ["class"]);
  return heading(() => (
    <TooltipGroup>
      <div {...rest} {...domAttrs(sidebarPart("group-actions"))} class={cx("zx-sidebar", local.class)} />
    </TooltipGroup>
  ));
}

export type SidebarMenuProps = JSX.HTMLAttributes<HTMLDivElement> & {
  size?: SidebarSize;
  focusRing?: boolean;
};

export function SidebarMenu(props: SidebarMenuProps): JSX.Element {
  const [local, rest] = splitProps(props, ["size", "focusRing", "class", "children", "ref"]);
  const behavior = createBehavior(sidebarMenuBehavior, () => ({ focusRing: local.focusRing ?? true }));
  return (
    <div
      {...rest}
      {...domAttrs(sidebarPart("menu"))}
      data-zx-size={local.size}
      class={cx("zx-sidebar", local.class)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <div data-part="highlight" aria-hidden="true" />
      <div data-part="indicator" aria-hidden="true" />
      <div data-part="focus-ring" aria-hidden="true" />
      <ul data-part="menu-list">{local.children}</ul>
    </div>
  );
}

export function SidebarMenuItem(props: JSX.LiHTMLAttributes<HTMLLIElement>): JSX.Element {
  const [local, rest] = splitProps(props, ["class"]);
  return (
    <li
      {...rest}
      {...(domAttrs(sidebarPart("menu-item")) as JSX.LiHTMLAttributes<HTMLLIElement>)}
      class={cx("zx-sidebar", local.class)}
    />
  );
}

export const SidebarMenuSubItem = SidebarMenuItem;

/** 行的内容:图标或状态点、文字、其后元素。 */
function createRowContent(
  source: Accessor<JSX.Element>,
  icon: Accessor<JSX.Element>,
  dot: Accessor<SidebarDot | undefined>,
  unread: Accessor<boolean>,
): JSX.Element {
  const label = createLabel(source);
  const image = children(icon);
  return (
    <>
      <Show
        when={image()}
        fallback={
          <Show when={dot()}>
            {(value) => (
              <span data-part="icon" aria-hidden="true">
                <span data-part="dot" data-dot={value()} />
              </span>
            )}
          </Show>
        }
      >
        <span data-part="icon" aria-hidden="true">
          {image()}
        </span>
      </Show>
      <Show when={label.text() !== ""}>
        <span data-part="label">
          <span aria-hidden="true">{label.text()}</span>
          <span>{label.text()}</span>
        </span>
      </Show>
      {label.elements()}
      <Show when={unread()}>
        <span data-part="sr-only">, unread</span>
      </Show>
    </>
  );
}

export type SidebarMenuButtonProps = Omit<JSX.HTMLAttributes<HTMLButtonElement>, "type" | "disabled"> & {
  isActive?: boolean;
  icon?: JSX.Element;
  status?: SidebarStatus;
  dot?: SidebarDot;
  size?: "default" | "sm" | "lg";
  variant?: "default" | "outline";
  disabled?: boolean;
  asChild?: (props: SlotProps) => JSX.Element;
};

export function SidebarMenuButton(props: SidebarMenuButtonProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "isActive",
    "icon",
    "status",
    "dot",
    "size",
    "variant",
    "disabled",
    "asChild",
    "class",
    "children",
    "onClick",
    "ref",
  ]);
  const handleClick: JSX.EventHandler<HTMLButtonElement, MouseEvent> = (event) => {
    if (local.disabled) event.preventDefault();
    else callHandler(local.onClick, event);
  };
  const merged = mergeProps(
    rest,
    () =>
      domAttrs(
        sidebarMenuButtonAttrs({
          isActive: local.isActive,
          status: local.status,
          size: local.size,
          variant: local.variant,
          disabled: local.disabled,
        }),
      ),
    {
      get class() {
        return cx("zx-sidebar", local.class);
      },
      onClick: handleClick,
      ref: local.ref,
      children: createRowContent(
        () => local.children,
        () => local.icon,
        () => sidebarDot(local.status, local.dot),
        () => local.status === "unread",
      ),
    },
  );
  return local.asChild ? (
    local.asChild(merged as unknown as SlotProps)
  ) : (
    <button {...(merged as JSX.ButtonHTMLAttributes<HTMLButtonElement>)} type="button" />
  );
}

export type SidebarMenuSubButtonProps = JSX.AnchorHTMLAttributes<HTMLElement> & {
  size?: "sm" | "md";
  icon?: JSX.Element;
  isActive?: boolean;
  asChild?: (props: SlotProps) => JSX.Element;
};

export function SidebarMenuSubButton(props: SidebarMenuSubButtonProps): JSX.Element {
  const [local, rest] = splitProps(props, ["size", "icon", "isActive", "asChild", "href", "class", "children", "ref"]);
  const merged = mergeProps(
    rest,
    () => domAttrs(sidebarMenuSubButtonAttrs({ isActive: local.isActive, size: local.size })),
    {
      get class() {
        return cx("zx-sidebar", local.class);
      },
      ref: local.ref,
      children: createRowContent(
        () => local.children,
        () => local.icon,
        () => undefined,
        () => false,
      ),
    },
  );
  if (local.asChild) return local.asChild(merged as unknown as SlotProps);
  return (
    <Show
      when={local.href !== undefined}
      fallback={<button {...(merged as unknown as JSX.ButtonHTMLAttributes<HTMLButtonElement>)} type="button" />}
    >
      <a {...(merged as JSX.AnchorHTMLAttributes<HTMLAnchorElement>)} href={local.href} />
    </Show>
  );
}

export type SidebarMenuActionProps = SidebarGroupActionProps & { showOnHover?: boolean };

export function SidebarMenuAction(props: SidebarMenuActionProps): JSX.Element {
  return <ActionButton {...props} name="menu-action" />;
}

export type SidebarMenuActionsProps = JSX.HTMLAttributes<HTMLDivElement> & { showOnHover?: boolean };

export function SidebarMenuActions(props: SidebarMenuActionsProps): JSX.Element {
  const [local, rest] = splitProps(props, ["showOnHover", "class"]);
  return (
    <TooltipGroup>
      <div
        {...rest}
        {...domAttrs(sidebarPart("menu-actions"))}
        class={cx("zx-sidebar", local.class)}
        data-show-on-hover={local.showOnHover ? "" : undefined}
      />
    </TooltipGroup>
  );
}

export function SidebarMenuBadge(props: JSX.HTMLAttributes<HTMLSpanElement>): JSX.Element {
  const [local, rest] = splitProps(props, ["class"]);
  return <span {...rest} {...domAttrs(sidebarPart("menu-badge"))} class={cx("zx-sidebar", local.class)} />;
}

export type SidebarMenuSkeletonProps = JSX.HTMLAttributes<HTMLDivElement> & { showIcon?: boolean };

export function SidebarMenuSkeleton(props: SidebarMenuSkeletonProps): JSX.Element {
  const [local, rest] = splitProps(props, ["showIcon", "class"]);
  return (
    <div {...rest} {...domAttrs(sidebarPart("skeleton"))} class={cx("zx-sidebar", local.class)} aria-hidden="true">
      <Show when={local.showIcon}>
        <span data-part="skeleton-icon" />
      </Show>
      <span data-part="skeleton-text" />
    </div>
  );
}

export type SidebarMenuSubProps = JSX.HTMLAttributes<HTMLDivElement> & { open?: boolean };

export function SidebarMenuSub(props: SidebarMenuSubProps): JSX.Element {
  const [local, rest] = splitProps(props, ["open", "class", "children", "ref"]);
  const behavior = createBehavior(sidebarSubBehavior, () => ({ open: local.open ?? true }));
  return (
    <div
      {...rest}
      {...domAttrs(sidebarPart("sub"))}
      class={cx("zx-sidebar", local.class)}
      data-open={String(local.open ?? true)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <div data-part="collapse-content">
        <div data-part="sub-list">
          <div data-part="indicator" aria-hidden="true" />
          <ul>{local.children}</ul>
        </div>
      </div>
    </div>
  );
}
