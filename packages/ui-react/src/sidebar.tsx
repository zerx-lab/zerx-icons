import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/sidebar.css";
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
  Children,
  cloneElement,
  createContext,
  isValidElement,
  useContext,
  useId,
  useLayoutEffect,
  useRef,
  useState,
  type AnchorHTMLAttributes,
  type ButtonHTMLAttributes,
  type ComponentPropsWithRef,
  type MouseEvent,
  type ReactElement,
  type ReactNode,
  type RefObject,
} from "react";
import { Portal, Slot, reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";
import { Button, type ButtonProps } from "./button.tsx";
import { Icon } from "./icon.tsx";
import { KbdGroup } from "./kbd.tsx";
import { SurfaceContext } from "./surface.ts";
import { Tooltip, TooltipGroup } from "./tooltip.tsx";

export type {
  SidebarCollapsible,
  SidebarDot,
  SidebarPeek,
  SidebarSide,
  SidebarSize,
  SidebarStatus,
  SidebarVariant,
} from "@zerx-ui/core/sidebar";

export interface SidebarContextValue {
  state: "expanded" | "collapsed";
  open: boolean;
  setOpen: (open: boolean | ((previous: boolean) => boolean)) => void;
  openMobile: boolean;
  setOpenMobile: (open: boolean | ((previous: boolean) => boolean)) => void;
  isMobile: boolean;
  toggleSidebar: () => void;
  isPeeking: boolean;
  width: string;
  side: SidebarSide;
  shortcut: string | null;
  peek: SidebarPeek;
}

interface InternalValue extends SidebarContextValue {
  widthMobile: string;
  dragging: boolean;
  setDragging: (dragging: boolean) => void;
  resize: (width: number) => void;
  setSide: (side: SidebarSide) => void;
  root: RefObject<HTMLDivElement | null>;
}

const SidebarContext = createContext<InternalValue | null>(null);

function useInternal(): InternalValue {
  const context = useContext(SidebarContext);
  if (!context) throw new Error("Sidebar 的部件和 useSidebar() 要放在 <SidebarProvider> 里");
  return context;
}

export function useSidebar(): SidebarContextValue {
  return useInternal();
}

export interface SidebarProviderProps extends ComponentPropsWithRef<"div"> {
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  persist?: boolean;
  peek?: SidebarPeek;
  shortcut?: string | null;
  mobileBreakpoint?: number;
  width?: string;
  widthMobile?: string;
}

export function SidebarProvider({
  open: openProp,
  defaultOpen = true,
  onOpenChange,
  persist = true,
  peek = "none",
  shortcut: shortcutProp,
  mobileBreakpoint = SIDEBAR_BREAKPOINT,
  width: widthProp = SIDEBAR_WIDTH,
  widthMobile = SIDEBAR_WIDTH_MOBILE,
  className,
  style,
  children,
  ref,
  ...props
}: SidebarProviderProps): ReactNode {
  const [open, setOpen] = useControllable(openProp, defaultOpen, (next) => {
    if (persist) writeSidebarCookie(next);
    onOpenChange?.(next);
  });
  const [openMobile, setOpenMobile] = useControllable(undefined, false);
  const [isMobile, setMobile] = useState(false);
  const [peeking, setPeeking] = useState(false);
  const [dragging, setDragging] = useState(false);
  const [side, setSide] = useState<SidebarSide>("left");
  // 拖出来的宽度盖过 `width`,直到 `width` 变了。
  const [dragged, setDragged] = useState<{ base: string; width: string } | null>(null);
  const width = dragged?.base === widthProp ? dragged.width : widthProp;
  const isPeeking = peeking && !open && !isMobile && peek !== "none";
  const shortcut = sidebarShortcut(side, shortcutProp);
  const toggleSidebar = () => {
    if (isMobile) setOpenMobile((value) => !value);
    else setOpen((value) => !value);
  };

  const root = useRef<HTMLDivElement>(null);
  const [behaviorRef] = useBehavior(sidebarProviderBehavior, {
    open,
    shortcut,
    peek,
    peeking: isPeeking,
    dragging,
    breakpoint: mobileBreakpoint,
    onToggle: toggleSidebar,
    onPeekingChange: setPeeking,
    onMobileChange: setMobile,
  });
  const rootRef = useMergedRefs<HTMLDivElement>(root, behaviorRef, ref);
  const attrs = reactProps(sidebarPart("provider"));
  const context: InternalValue = {
    state: open ? "expanded" : "collapsed",
    open,
    setOpen,
    openMobile,
    setOpenMobile,
    isMobile,
    toggleSidebar,
    isPeeking,
    width,
    side,
    shortcut,
    peek,
    widthMobile,
    dragging,
    setDragging,
    resize: (next) => setDragged({ base: widthProp, width: `${next}px` }),
    setSide,
    root,
  };

  return (
    <SidebarContext value={context}>
      <div
        {...props}
        {...attrs}
        className={cx(attrs.className, className)}
        style={{ ...sidebarProviderVars(width, widthMobile), ...style }}
        ref={rootRef}
      >
        {children}
      </div>
    </SidebarContext>
  );
}

export interface SidebarProps extends ComponentPropsWithRef<"div"> {
  side?: SidebarSide;
  variant?: SidebarVariant;
  collapsible?: SidebarCollapsible;
  rail?: boolean;
  railTooltipOpen?: boolean;
  bordered?: boolean;
}

export function Sidebar(props: SidebarProps): ReactNode {
  const { isMobile, setSide } = useInternal();
  const { side = "left", collapsible = "offcanvas" } = props;
  useLayoutEffect(() => setSide(side), [side, setSide]);
  // 跨过断点时先让桌面列淡出,再换成抽屉。
  const [gone, setGone] = useState(false);
  const [returned, setReturned] = useState(false);
  if (!isMobile && gone) {
    setGone(false);
    setReturned(true);
  }
  if (collapsible === "none") return <StaticSidebar {...props} />;
  if (isMobile && gone) return <DrawerSidebar {...props} />;
  return <ColumnSidebar {...props} appear={returned} onDissolved={() => setGone(true)} />;
}

/** 列与浮层里的面板;卡片外观时抬高表面级别。 */
function Panel({ raised, children }: { raised: boolean; children: ReactNode }): ReactNode {
  const substrate = useContext(SurfaceContext);
  const level = sidebarSurface(substrate);
  return (
    <div data-part="panel" data-sidebar="panel">
      <div {...reactProps(sidebarPart("card"))} data-surface={level}>
        <SurfaceContext value={raised ? level : substrate}>{children}</SurfaceContext>
      </div>
    </div>
  );
}

function StaticSidebar({
  side,
  variant,
  collapsible,
  rail: _rail,
  railTooltipOpen: _tooltip,
  bordered,
  className,
  children,
  ...props
}: SidebarProps): ReactNode {
  const attrs = reactProps(sidebarAttrs({ side, variant, collapsible, bordered }));
  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)}>
      <div data-part="clip">
        <Panel raised={variant === "floating"}>{children}</Panel>
      </div>
    </div>
  );
}

function ColumnSidebar({
  side = "left",
  variant,
  collapsible,
  rail = true,
  railTooltipOpen,
  bordered,
  appear,
  onDissolved,
  className,
  children,
  ref,
  ...props
}: SidebarProps & { appear: boolean; onDissolved: () => void }): ReactNode {
  const context = useInternal();
  const { open, peek, isPeeking } = context;
  const [behaviorRef] = useBehavior(sidebarBehavior, {
    open,
    side,
    peeking: isPeeking,
    mobile: context.isMobile,
    appear,
    width: context.width,
    onOpenChange: context.setOpen,
    onResize: context.resize,
    onDraggingChange: context.setDragging,
    onDissolved,
  });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(sidebarAttrs({ side, variant, collapsible, bordered, open }));

  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
      <div data-part="clip">
        <Panel raised={variant === "floating" || isPeeking}>{children}</Panel>
        {rail && <SidebarRail tooltipOpen={railTooltipOpen} />}
      </div>
      {peek !== "none" && <button {...reactProps(sidebarPeekEdgeAttrs({ peeking: isPeeking }))} />}
    </div>
  );
}

function DrawerSidebar(props: SidebarProps): ReactNode {
  const { openMobile } = useInternal();
  const [held, setHeld] = useState(openMobile);
  if (openMobile && !held) setHeld(true);
  if (!openMobile && !held) return null;
  return (
    <Portal>
      <Drawer {...props} onExitComplete={() => setHeld(false)} />
    </Portal>
  );
}

function Drawer({
  side = "left",
  variant: _variant,
  collapsible: _collapsible,
  rail: _rail,
  railTooltipOpen: _tooltip,
  bordered: _bordered,
  onExitComplete,
  className,
  style,
  children,
  ref,
  ...props
}: SidebarProps & { onExitComplete: () => void }): ReactNode {
  const context = useInternal();
  const substrate = useContext(SurfaceContext);
  const [behaviorRef] = useBehavior(sidebarDrawerBehavior, {
    open: context.openMobile,
    side,
    source: () => context.root.current,
    onOpenChange: context.setOpenMobile,
    onExitComplete,
  });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(sidebarDrawerAttrs({ side, substrate }));
  return (
    <>
      <div {...reactProps(sidebarPart("scrim"))} aria-hidden="true" />
      <div
        {...props}
        {...attrs}
        className={cx(attrs.className, className)}
        style={{ ...sidebarProviderVars(context.width, context.widthMobile), ...style }}
        ref={rootRef}
      >
        <SurfaceContext value={sidebarSurface(substrate, true)}>{children}</SurfaceContext>
      </div>
    </>
  );
}

export type SidebarTriggerProps = Omit<ButtonProps, "size" | "variant" | "label"> & { size?: "icon" | "icon-compact" };

export function SidebarTrigger({ size = "icon", onClick, className, children, ...props }: SidebarTriggerProps): ReactNode {
  const { open, openMobile, isMobile, side, shortcut, toggleSidebar } = useInternal();
  return (
    <Tooltip
      content={sidebarTriggerLabel(isMobile ? openMobile : open)}
      // 快捷键关闭时仍显示这一侧的默认键。
      shortcut={shortcut ?? sidebarShortcut(side, undefined) ?? undefined}
      side="bottom"
    >
      <Button
        {...props}
        {...reactProps(sidebarTriggerAttrs({ side }))}
        variant="ghost"
        size={size}
        label="Toggle Sidebar"
        className={cx("zx-sidebar-trigger", className)}
        onClick={(event) => {
          onClick?.(event);
          if (!event.defaultPrevented) toggleSidebar();
        }}
      >
        {children ?? <Icon glyph={panelIcon} />}
      </Button>
    </Tooltip>
  );
}

export type SidebarRailProps = ComponentPropsWithRef<"button"> & { tooltipOpen?: boolean };

export function SidebarRail({ tooltipOpen, className, ...props }: SidebarRailProps): ReactNode {
  const { side, shortcut, dragging } = useInternal();
  const attrs = reactProps(sidebarRailAttrs({ lit: tooltipOpen === true }));
  return (
    <Tooltip
      content={
        <span className="zx-sidebar-rail-tip">
          <span>
            <b>Drag</b> to resize
          </span>
          <span>
            <b>Click</b> to collapse
            {shortcut !== null && <KbdGroup keys={[shortcut]} tone="inverted" />}
          </span>
        </span>
      }
      side={side === "left" ? "right" : "left"}
      sideOffset={8}
      followCursor="y"
      open={dragging ? false : tooltipOpen}
    >
      <button {...props} {...attrs} className={cx(attrs.className, className)} />
    </Tooltip>
  );
}

/** 只带属性和类名的部件。 */
function part<Tag extends "div" | "main">(Element: Tag, name: string, extra?: { role: string }) {
  return function Part({ className, ...props }: ComponentPropsWithRef<Tag>): ReactNode {
    const attrs = reactProps(sidebarPart(name));
    const Component = Element as "div";
    return <Component {...(props as ComponentPropsWithRef<"div">)} {...attrs} {...extra} className={cx(attrs.className, className)} />;
  };
}

export const SidebarInset = part("main", "inset");
export const SidebarHeader = part("div", "header");
export const SidebarFooter = part("div", "footer");
export const SidebarSeparator = part("div", "separator", { role: "separator" });
export const SidebarGroupContent = part("div", "group-content");

export type SidebarInputProps = ComponentPropsWithRef<"input"> & { onValueChange?: (value: string) => void };

export function SidebarInput({ onValueChange, onChange, className, ...props }: SidebarInputProps): ReactNode {
  const attrs = reactProps(sidebarPart("input"));
  return (
    <input
      {...props}
      {...attrs}
      className={cx(attrs.className, className)}
      onChange={(event) => {
        onChange?.(event);
        onValueChange?.(event.target.value);
      }}
    />
  );
}

export type SidebarContentProps = ComponentPropsWithRef<"div"> & { viewportClassName?: string };

export function SidebarContent({ viewportClassName, className, children, ref, ...props }: SidebarContentProps): ReactNode {
  const [behaviorRef] = useBehavior(sidebarContentBehavior, undefined);
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(sidebarPart("content"));
  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
      <div data-part="viewport" data-zx-scroll-fade="y" className={viewportClassName}>
        <div data-part="viewport-content">{children}</div>
      </div>
      <div data-part="scrollbar" aria-hidden="true">
        <div data-part="thumb" />
      </div>
    </div>
  );
}

interface GroupValue {
  open: boolean;
  toggle: () => void;
  id: string;
}

const GroupContext = createContext<GroupValue | null>(null);

export interface SidebarGroupProps extends ComponentPropsWithRef<"div"> {
  collapsible?: boolean;
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
}

export function SidebarGroup({
  collapsible = false,
  open: openProp,
  defaultOpen = true,
  onOpenChange,
  className,
  children,
  ...props
}: SidebarGroupProps): ReactNode {
  const [open, setOpen] = useControllable(openProp, defaultOpen, onOpenChange);
  const id = useId();
  const attrs = reactProps(sidebarPart("group"));
  const header: ReactNode[] = [];
  const body: ReactNode[] = [];
  for (const child of Children.toArray(children)) {
    const type = isValidElement(child) ? child.type : null;
    const heading = type === SidebarGroupLabel || type === SidebarGroupAction || type === SidebarGroupActions;
    (heading ? header : body).push(child);
  }
  return (
    <GroupContext value={collapsible ? { open, toggle: () => setOpen((value) => !value), id } : null}>
      <div
        {...props}
        {...attrs}
        className={cx(attrs.className, className)}
        data-collapsible={collapsible ? "" : undefined}
        data-state={collapsible && !open ? "closed" : "open"}
      >
        {header.length > 0 && <div data-part="group-header">{header}</div>}
        {collapsible ? (
          <GroupBody open={open} id={id}>
            {body}
          </GroupBody>
        ) : (
          body
        )}
      </div>
    </GroupContext>
  );
}

function GroupBody({ open, id, children }: { open: boolean; id: string; children: ReactNode }): ReactNode {
  const [behaviorRef] = useBehavior(sidebarCollapseBehavior, { open });
  return (
    <div {...reactProps(sidebarPart("collapse"))} id={id} data-open={String(open)} ref={behaviorRef}>
      <div data-part="collapse-content">{children}</div>
    </div>
  );
}

/** 文字归到一个可截断的标签里,其余元素保持原样。 */
function splitLabel(children: ReactNode): { text: ReactNode[]; rest: ReactNode[] } {
  const text: ReactNode[] = [];
  const rest: ReactNode[] = [];
  for (const child of Children.toArray(children)) (isValidElement(child) ? rest : text).push(child);
  return { text, rest };
}

type ParentElement = ReactElement<{ children?: ReactNode }>;

export type SidebarGroupLabelProps = ComponentPropsWithRef<"div"> & { asChild?: boolean };

export function SidebarGroupLabel({ asChild = false, className, children, onClick, ...props }: SidebarGroupLabelProps): ReactNode {
  const group = useContext(GroupContext);
  const attrs = reactProps(sidebarPart("group-label"));
  const content = (label: ReactNode) => {
    const { text, rest } = splitLabel(label);
    return (
      <>
        {text.length > 0 && <span data-part="group-text">{text}</span>}
        {rest}
        {group && (
          <span data-part="group-chevron" aria-hidden="true">
            <Icon glyph={chevronRight} />
          </span>
        )}
      </>
    );
  };
  const merged = {
    ...props,
    ...attrs,
    className: cx(attrs.className, className),
    "aria-expanded": group ? group.open : undefined,
    "aria-controls": group?.id,
    onClick: (event: MouseEvent<HTMLDivElement>) => {
      onClick?.(event);
      if (!event.defaultPrevented) group?.toggle();
    },
  };
  if (asChild) {
    const child = Children.only(children) as ParentElement;
    return <Slot {...merged}>{cloneElement(child, { children: content(child.props.children) })}</Slot>;
  }
  if (group) {
    return (
      <button {...(merged as unknown as ComponentPropsWithRef<"button">)} type="button">
        {content(children)}
      </button>
    );
  }
  return <div {...merged}>{content(children)}</div>;
}

export type SidebarGroupActionProps = ComponentPropsWithRef<"button"> & { label?: string; asChild?: boolean };

/** 分区与行的 24px 动作按钮。有下拉菜单的不挂 tooltip。 */
function ActionButton({
  name,
  label,
  asChild = false,
  className,
  onClick,
  ...props
}: SidebarGroupActionProps & { name: "group-action" | "menu-action"; "data-show-on-hover"?: "" }): ReactNode {
  const attrs = reactProps(sidebarPart(name));
  const merged = {
    ...props,
    ...attrs,
    "aria-label": label ?? props["aria-label"],
    className: cx(attrs.className, className),
    onClick: (event: MouseEvent<HTMLButtonElement>) => {
      event.stopPropagation();
      onClick?.(event);
    },
  };
  const element = asChild ? <Slot {...merged} /> : <button type="button" {...merged} />;
  if (label === undefined || props["aria-haspopup"]) return element;
  return <Tooltip content={label}>{element}</Tooltip>;
}

export function SidebarGroupAction(props: SidebarGroupActionProps): ReactNode {
  return <ActionButton {...props} name="group-action" />;
}

export function SidebarGroupActions({ className, ...props }: ComponentPropsWithRef<"div">): ReactNode {
  const attrs = reactProps(sidebarPart("group-actions"));
  return (
    <TooltipGroup>
      <div {...props} {...attrs} className={cx(attrs.className, className)} />
    </TooltipGroup>
  );
}

export interface SidebarMenuProps extends ComponentPropsWithRef<"div"> {
  size?: SidebarSize;
  focusRing?: boolean;
}

export function SidebarMenu({ size, focusRing = true, className, children, ref, ...props }: SidebarMenuProps): ReactNode {
  const [behaviorRef] = useBehavior(sidebarMenuBehavior, { focusRing });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(sidebarPart("menu"));
  return (
    <div {...props} {...attrs} data-zx-size={size} className={cx(attrs.className, className)} ref={rootRef}>
      <div data-part="highlight" aria-hidden="true" />
      <div data-part="indicator" aria-hidden="true" />
      <div data-part="focus-ring" aria-hidden="true" />
      <ul data-part="menu-list">{children}</ul>
    </div>
  );
}

export function SidebarMenuItem({ className, ...props }: ComponentPropsWithRef<"li">): ReactNode {
  const attrs = reactProps(sidebarPart("menu-item"));
  return <li {...props} {...attrs} className={cx(attrs.className, className)} />;
}

export const SidebarMenuSubItem = SidebarMenuItem;

function rowContent(children: ReactNode, icon: ReactNode, dot?: SidebarDot, unread?: boolean): ReactNode {
  const { text, rest } = splitLabel(children);
  return (
    <>
      {icon ? (
        <span data-part="icon" aria-hidden="true">
          {icon}
        </span>
      ) : (
        dot && (
          <span data-part="icon" aria-hidden="true">
            <span data-part="dot" data-dot={dot} />
          </span>
        )
      )}
      {text.length > 0 && (
        <span data-part="label">
          <span aria-hidden="true">{text}</span>
          <span>{text}</span>
        </span>
      )}
      {rest}
      {unread && <span data-part="sr-only">, unread</span>}
    </>
  );
}

export interface SidebarMenuButtonProps extends Omit<ButtonHTMLAttributes<HTMLElement>, "type" | "disabled"> {
  isActive?: boolean;
  icon?: ReactNode;
  status?: SidebarStatus;
  dot?: SidebarDot;
  size?: "default" | "sm" | "lg";
  variant?: "default" | "outline";
  disabled?: boolean;
  asChild?: boolean;
  ref?: ComponentPropsWithRef<"button">["ref"];
}

export function SidebarMenuButton({
  isActive,
  icon,
  status,
  dot,
  size,
  variant,
  disabled,
  asChild = false,
  className,
  children,
  onClick,
  ...props
}: SidebarMenuButtonProps): ReactNode {
  const attrs = reactProps(sidebarMenuButtonAttrs({ isActive, status, size, variant, disabled }));
  const merged = {
    ...props,
    ...attrs,
    className: cx(attrs.className, className),
    onClick: (event: MouseEvent<HTMLButtonElement>) => {
      if (disabled) event.preventDefault();
      else onClick?.(event);
    },
  };
  const content = (label: ReactNode) => rowContent(label, icon, sidebarDot(status, dot), status === "unread");
  if (asChild) {
    const child = Children.only(children) as ParentElement;
    return <Slot {...merged}>{cloneElement(child, { children: content(child.props.children) })}</Slot>;
  }
  return (
    <button {...merged} type="button">
      {content(children)}
    </button>
  );
}

export interface SidebarMenuSubButtonProps extends AnchorHTMLAttributes<HTMLElement> {
  size?: "sm" | "md";
  icon?: ReactNode;
  isActive?: boolean;
  asChild?: boolean;
}

export function SidebarMenuSubButton({
  size,
  icon,
  isActive,
  asChild = false,
  href,
  className,
  children,
  ...props
}: SidebarMenuSubButtonProps): ReactNode {
  const attrs = reactProps(sidebarMenuSubButtonAttrs({ isActive, size }));
  const merged = { ...props, ...attrs, className: cx(attrs.className, className) };
  if (asChild) {
    const child = Children.only(children) as ParentElement;
    return (
      <Slot {...merged}>{cloneElement(child, { children: rowContent(child.props.children, icon) })}</Slot>
    );
  }
  if (href === undefined) {
    return (
      <button {...(merged as ButtonHTMLAttributes<HTMLButtonElement>)} type="button">
        {rowContent(children, icon)}
      </button>
    );
  }
  return (
    <a {...merged} href={href}>
      {rowContent(children, icon)}
    </a>
  );
}

export type SidebarMenuActionProps = SidebarGroupActionProps & { showOnHover?: boolean };

export function SidebarMenuAction({ showOnHover = false, ...props }: SidebarMenuActionProps): ReactNode {
  return <ActionButton {...props} name="menu-action" data-show-on-hover={showOnHover ? "" : undefined} />;
}

export type SidebarMenuActionsProps = ComponentPropsWithRef<"div"> & { showOnHover?: boolean };

export function SidebarMenuActions({ showOnHover = false, className, ...props }: SidebarMenuActionsProps): ReactNode {
  const attrs = reactProps(sidebarPart("menu-actions"));
  return (
    <TooltipGroup>
      <div
        {...props}
        {...attrs}
        className={cx(attrs.className, className)}
        data-show-on-hover={showOnHover ? "" : undefined}
      />
    </TooltipGroup>
  );
}

export function SidebarMenuBadge({ className, ...props }: ComponentPropsWithRef<"span">): ReactNode {
  const attrs = reactProps(sidebarPart("menu-badge"));
  return <span {...props} {...attrs} className={cx(attrs.className, className)} />;
}

export type SidebarMenuSkeletonProps = ComponentPropsWithRef<"div"> & { showIcon?: boolean };

export function SidebarMenuSkeleton({ showIcon = false, className, ...props }: SidebarMenuSkeletonProps): ReactNode {
  const attrs = reactProps(sidebarPart("skeleton"));
  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} aria-hidden="true">
      {showIcon && <span data-part="skeleton-icon" />}
      <span data-part="skeleton-text" />
    </div>
  );
}

export type SidebarMenuSubProps = ComponentPropsWithRef<"div"> & { open?: boolean };

export function SidebarMenuSub({ open = true, className, children, ref, ...props }: SidebarMenuSubProps): ReactNode {
  const [behaviorRef] = useBehavior(sidebarSubBehavior, { open });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(sidebarPart("sub"));
  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} data-open={String(open)} ref={rootRef}>
      <div data-part="collapse-content">
        <div data-part="sub-list">
          <div data-part="indicator" aria-hidden="true" />
          <ul>{children}</ul>
        </div>
      </div>
    </div>
  );
}
