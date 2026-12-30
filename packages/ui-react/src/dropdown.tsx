import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/dropdown.css";
import { cx } from "@zerx-ui/core/attrs";
import {
  dropdownAttrs,
  dropdownTriggerAttrs,
  dropdownTriggerBehavior,
  type DropdownContentOptions,
  type DropdownMenuOptions,
  type DropdownOptions,
  type DropdownTriggerOptions,
} from "@zerx-ui/core/dropdown";
import { createMenu, menuPanelBehavior } from "@zerx-ui/core/menu";
import {
  cloneElement,
  useContext,
  useState,
  type ComponentPropsWithRef,
  type HTMLAttributes,
  type ReactElement,
  type ReactNode,
  type Ref,
} from "react";
import { Slot, reactProps, useBehavior, useMergedRefs } from "./adapter.ts";
import { MenuContext, MenuList, MenuPopup, useCreateMenuRoot, useMenuRoot } from "./menu.tsx";
import { SurfaceContext } from "./surface.ts";

export { canCreate, createItemLabel, filterByQuery, type DropdownSize } from "@zerx-ui/core/dropdown";
export {
  MenuEmpty as DropdownEmpty,
  MenuItem,
  MenuLabel as DropdownLabel,
  MenuSearch as DropdownSearch,
  MenuSeparator as DropdownSeparator,
  MenuSub as DropdownSub,
  MenuSubContent as DropdownSubContent,
  MenuSubTrigger as DropdownSubTrigger,
  type MenuEmptyProps as DropdownEmptyProps,
  type MenuItemProps,
  type MenuLabelProps as DropdownLabelProps,
  type MenuSearchProps as DropdownSearchProps,
  type MenuSeparatorProps as DropdownSeparatorProps,
  type MenuSubContentProps as DropdownSubContentProps,
  type MenuSubProps as DropdownSubProps,
  type MenuSubTriggerProps as DropdownSubTriggerProps,
} from "./menu.tsx";

export interface DropdownProps extends ComponentPropsWithRef<"div">, DropdownOptions {}

export function Dropdown({
  "aria-label": label,
  multiple = false,
  size,
  className,
  children,
  ref,
  ...props
}: DropdownProps): ReactNode {
  const substrate = useContext(SurfaceContext);
  const [menu] = useState(() => createMenu());
  const [behaviorRef] = useBehavior(menuPanelBehavior, { menu, multiple });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(dropdownAttrs({ "aria-label": label, multiple, size, substrate }));
  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
      <MenuList menu={menu} multiple={multiple} size={size} open={undefined} substrate={substrate} focusRing>
        {children}
      </MenuList>
    </div>
  );
}

export interface DropdownMenuProps extends DropdownMenuOptions {
  children?: ReactNode;
}

export function DropdownMenu({ children, ...options }: DropdownMenuProps): ReactNode {
  const root = useCreateMenuRoot(options);
  return <MenuContext value={root}>{children}</MenuContext>;
}

export interface DropdownTriggerProps extends Omit<HTMLAttributes<HTMLElement>, "children">, DropdownTriggerOptions {
  /** 打开菜单的唯一元素,要能接收 `ref` 和原生属性。 */
  children: ReactElement<{ id?: string }>;
  ref?: Ref<HTMLElement>;
}

export function DropdownTrigger({
  children,
  disabled,
  openOnHover,
  delay,
  closeDelay,
  ref,
  ...props
}: DropdownTriggerProps): ReactNode {
  const root = useMenuRoot();
  const off = root.disabled || disabled === true;
  const [behaviorRef] = useBehavior(dropdownTriggerBehavior, {
    menu: root.menu,
    open: root.open,
    disabled: off,
    openOnHover,
    delay,
    closeDelay,
    onOpenChange: root.setOpen,
  });
  const rootRef = useMergedRefs<HTMLElement>(behaviorRef, ref);
  const attrs = reactProps(dropdownTriggerAttrs({ id: root.id, open: root.open, disabled: off, size: root.size }));
  return (
    <Slot {...props} {...attrs} ref={rootRef}>
      {/* 面板靠 trigger 的 id 命名,子元素自己的 id 不能盖掉它。 */}
      {cloneElement(children, { id: undefined })}
    </Slot>
  );
}

export interface DropdownContentProps extends ComponentPropsWithRef<"div">, DropdownContentOptions {}

export function DropdownContent({
  multiple,
  side,
  align,
  sideOffset,
  collisionBoundary,
  collisionPadding,
  width,
  ...props
}: DropdownContentProps): ReactNode {
  const root = useMenuRoot();
  return (
    <MenuPopup
      {...props}
      menu={root.menu}
      id={root.id}
      open={root.open}
      onOpenChange={root.setOpen}
      size={root.size}
      config={{ multiple, side, align, sideOffset, collisionBoundary, collisionPadding, width }}
    />
  );
}
