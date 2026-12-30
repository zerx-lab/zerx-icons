import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/context-menu.css";
import { cx } from "@zerx-ui/core/attrs";
import {
  contextMenuContentAttrs,
  contextMenuPopupOptions,
  contextMenuTriggerAttrs,
  contextMenuTriggerBehavior,
  createContextMenu,
  type ContextMenuState,
} from "@zerx-ui/core/context-menu";
import type { MenuSize } from "@zerx-ui/core/menu";
import { createContext, useContext, useState, type ComponentPropsWithRef, type ReactNode } from "react";
import { Slot, reactProps, useBehavior, useMergedRefs } from "./adapter.ts";
import { MenuContext, MenuPopup, useCreateMenuRoot, useMenuRoot, type MenuPopupConfig } from "./menu.tsx";

/** 触发区与内容之间共用的指针锚点与焦点记录。 */
const ContextMenuContext = createContext<ContextMenuState | null>(null);

function useContextMenu(): ContextMenuState {
  const context = useContext(ContextMenuContext);
  if (!context) throw new Error("ContextMenu 的部件要放在 <ContextMenu> 里");
  return context;
}

export interface ContextMenuProps {
  onOpenChange?: (open: boolean) => void;
  disabled?: boolean;
  size?: MenuSize;
  children?: ReactNode;
}

export function ContextMenu({ children, ...options }: ContextMenuProps): ReactNode {
  const root = useCreateMenuRoot(options);
  const [context] = useState(createContextMenu);
  return (
    <ContextMenuContext value={context}>
      <MenuContext value={{ ...root, menu: context.menu }}>{children}</MenuContext>
    </ContextMenuContext>
  );
}

export interface ContextMenuTriggerProps extends ComponentPropsWithRef<"div"> {
  /** 不渲染容器,属性和行为加到唯一子元素上。 */
  asChild?: boolean;
  /** 本区域打开了菜单:在这里记下点中了什么。 */
  onOpen?: () => void;
  /** 哪些右键目标打开菜单;可编辑区域总是留给系统菜单。 */
  filter?: (target: Element) => boolean;
  disabled?: boolean;
}

export function ContextMenuTrigger({
  asChild,
  onOpen,
  filter,
  disabled,
  className,
  ref,
  ...props
}: ContextMenuTriggerProps): ReactNode {
  const context = useContextMenu();
  const root = useMenuRoot();
  const [behaviorRef] = useBehavior(contextMenuTriggerBehavior, {
    context,
    open: root.open,
    disabled: root.disabled || disabled === true,
    filter,
    onOpen,
    onOpenChange: root.setOpen,
  });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(contextMenuTriggerAttrs({ asChild }));
  const merged = { ...props, ...attrs, className: cx(attrs.className, className) || undefined, ref: rootRef };
  return asChild ? <Slot {...merged} /> : <div {...merged} />;
}

export interface ContextMenuContentProps
  extends ComponentPropsWithRef<"div">,
    Pick<MenuPopupConfig, "multiple" | "sideOffset" | "width" | "collisionPadding"> {}

export function ContextMenuContent({
  multiple,
  sideOffset,
  width = 288,
  collisionPadding = 0,
  ...props
}: ContextMenuContentProps): ReactNode {
  const context = useContextMenu();
  const root = useMenuRoot();
  const anchored = contextMenuPopupOptions(context);
  return (
    <MenuPopup
      {...props}
      menu={context.menu}
      id={root.id}
      open={root.open}
      onOpenChange={root.setOpen}
      size={root.size}
      popupAttrs={contextMenuContentAttrs}
      config={{ ...anchored, sideOffset: sideOffset ?? anchored.sideOffset, multiple, width, collisionPadding }}
    />
  );
}
