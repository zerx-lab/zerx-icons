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
import { createContext, mergeProps, splitProps, useContext, type JSX } from "solid-js";
import { createBehavior, domAttrs, mergeRefs, slot, SurfaceContext, type SlotProps } from "./adapter.ts";
import {
  createMenuPopup,
  createMenuRoot,
  MenuContext,
  MenuPopup,
  useMenu,
  type MenuPopupExtraOptions,
} from "./menu.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/context-menu.css";

/** 触发区与内容之间共用的指针锚点与焦点记录。 */
const ContextMenuContext = createContext<ContextMenuState>();

function useContextMenu(): ContextMenuState {
  const context = useContext(ContextMenuContext);
  if (!context) throw new Error("ContextMenu 的部件要放在 <ContextMenu> 里");
  return context;
}

export interface ContextMenuProps {
  onOpenChange?: (open: boolean) => void;
  disabled?: boolean;
  size?: MenuSize;
  children?: JSX.Element;
}

export function ContextMenu(props: ContextMenuProps): JSX.Element {
  const context = createContextMenu();
  const root = createMenuRoot(context.menu, props);
  return (
    <ContextMenuContext.Provider value={context}>
      <MenuContext.Provider value={root}>{props.children}</MenuContext.Provider>
    </ContextMenuContext.Provider>
  );
}

export type ContextMenuTriggerProps = JSX.HTMLAttributes<HTMLDivElement> & {
  /** 不渲染容器,把属性(含 `ref`)交给这个函数返回的元素。 */
  asChild?: (props: SlotProps) => JSX.Element;
  /** 本区域打开了菜单:在这里记下点中了什么。 */
  onOpen?: () => void;
  /** 哪些右键目标打开菜单;可编辑区域总是留给系统菜单。 */
  filter?: (target: Element) => boolean;
  disabled?: boolean;
};

export function ContextMenuTrigger(props: ContextMenuTriggerProps): JSX.Element {
  const context = useContextMenu();
  const root = useMenu();
  const [local, rest] = splitProps(props, ["asChild", "onOpen", "filter", "disabled", "class", "ref"]);
  const behavior = createBehavior(contextMenuTriggerBehavior, () => ({
    context,
    open: root.open(),
    disabled: root.disabled() || local.disabled === true,
    filter: local.filter,
    onOpen: local.onOpen,
    onOpenChange: root.setOpen,
  }));
  const attrs = () => contextMenuTriggerAttrs({ asChild: Boolean(local.asChild) });
  const merged = mergeProps(rest, () => domAttrs(attrs()), {
    get class() {
      return cx(attrs().class, local.class) || undefined;
    },
    ref: mergeRefs(behavior.ref, local.ref),
  });
  return slot("div", local.asChild, merged as SlotProps);
}

export type ContextMenuContentProps = JSX.HTMLAttributes<HTMLDivElement> &
  Pick<MenuPopupExtraOptions, "multiple" | "sideOffset" | "width" | "collisionPadding">;

export function ContextMenuContent(props: ContextMenuContentProps): JSX.Element {
  const context = useContextMenu();
  const root = useMenu();
  const substrate = useContext(SurfaceContext);
  const [local, rest] = splitProps(props, ["multiple", "sideOffset", "width", "collisionPadding"]);
  const popup = createMenuPopup(root, () => {
    const anchored = contextMenuPopupOptions(context);
    return {
      ...anchored,
      sideOffset: local.sideOffset ?? anchored.sideOffset,
      multiple: local.multiple,
      width: local.width ?? 288,
      collisionPadding: local.collisionPadding ?? 0,
    };
  });
  return (
    <MenuPopup
      {...rest}
      popup={popup}
      multiple={local.multiple}
      attrs={contextMenuContentAttrs({ id: root.id, size: root.size(), substrate: substrate() })}
    />
  );
}
