import { cx } from "@zerx-ui/core/attrs";
import {
  createDropdownMenu,
  dropdownAttrs,
  dropdownBehavior,
  dropdownContentAttrs,
  dropdownEmptyAttrs,
  dropdownLabelAttrs,
  dropdownSearchAttrs,
  dropdownSearchBehavior,
  dropdownSearchInputAttrs,
  dropdownSeparatorAttrs,
  dropdownSubContentAttrs,
  dropdownSubTriggerAttrs,
  dropdownSubTriggerBehavior,
  dropdownTriggerAttrs,
  dropdownTriggerBehavior,
  type DropdownContentOptions,
  type DropdownMenuOptions,
  type DropdownOptions,
  type DropdownSearchOptions,
  type DropdownSubContentOptions,
  type DropdownSubOptions,
  type DropdownSubTriggerOptions,
  type DropdownTriggerOptions,
} from "@zerx-ui/core/dropdown";
import { chevronRight, search } from "@zerx-ui/core/glyphs";
import { createRenderEffect, createUniqueId, onCleanup, splitProps, useContext, type JSX } from "solid-js";
import {
  createBehavior,
  createChildElement,
  createControllable,
  domAttrs,
  mergeRefs,
  SurfaceContext,
} from "./adapter.ts";
import { Icon } from "./icon.tsx";
import {
  createMenuPopup,
  MenuContext,
  createMenuBand,
  MenuPopup,
  MenuRow,
  MenuScope,
  useMenu,
  useMenuList,
  type MenuContextValue,
  type MenuListContextValue,
} from "./menu.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/dropdown.css";

export { canCreate, createItemLabel, filterByQuery, type DropdownSize } from "@zerx-ui/core/dropdown";
export { MenuItem, type MenuItemProps } from "./menu.tsx";

export type DropdownProps = JSX.HTMLAttributes<HTMLDivElement> & DropdownOptions;

/** 常驻在页面里的面板。 */
export function Dropdown(props: DropdownProps): JSX.Element {
  const [local, rest] = splitProps(props, ["aria-label", "multiple", "size", "class", "children", "ref"]);
  const substrate = useContext(SurfaceContext);
  const list: MenuListContextValue = {
    menu: createDropdownMenu(),
    multiple: () => local.multiple ?? false,
    size: () => local.size,
    query: {},
  };
  const panel = createBehavior(dropdownBehavior, () => ({ menu: list.menu, multiple: local.multiple }));
  return (
    <div
      {...rest}
      {...domAttrs(
        dropdownAttrs({
          "aria-label": local["aria-label"],
          multiple: local.multiple,
          size: local.size,
          substrate: substrate(),
        }),
      )}
      class={cx("zx-menu zx-dropdown", local.class)}
      ref={mergeRefs(panel.ref, local.ref)}
    >
      <MenuScope list={list} focusRing>
        {local.children}
      </MenuScope>
    </div>
  );
}

export type DropdownMenuProps = DropdownMenuOptions & {
  children?: JSX.Element;
};

export function DropdownMenu(props: DropdownMenuProps): JSX.Element {
  const [open, setOpen] = createControllable(
    () => props.open,
    props.defaultOpen ?? false,
    (next) => props.onOpenChange?.(next),
  );
  const context: MenuContextValue = {
    menu: createDropdownMenu(),
    open,
    setOpen,
    id: createUniqueId(),
    size: () => props.size,
    disabled: () => props.disabled ?? false,
    query: {},
  };
  return (
    <MenuContext.Provider value={context}>
      {props.children}
      <ReleaseAnchor menu={context.menu} />
    </MenuContext.Provider>
  );
}

/**
 * 整个菜单卸载时(如行被自己的菜单删掉)先放开触发器,再销毁弹层:焦点回到打开前的元素,而不是马上消失的
 * 触发器。Solid 从后往前清理,所以要放在子节点之后。
 */
function ReleaseAnchor(props: { menu: MenuContextValue["menu"] }): JSX.Element {
  createRenderEffect(() => {
    const menu = props.menu;
    onCleanup(() => (menu.anchor = null));
  });
  return null;
}

export type DropdownTriggerProps = DropdownTriggerOptions & {
  /** 打开菜单的唯一元素,通常是 `Button`。 */
  children: JSX.Element;
};

export function DropdownTrigger(props: DropdownTriggerProps): JSX.Element {
  const root = useMenu();
  const disabled = () => root.disabled() || (props.disabled ?? false);
  const trigger = createBehavior(dropdownTriggerBehavior, () => ({
    menu: root.menu,
    open: root.open(),
    disabled: disabled(),
    openOnHover: props.openOnHover,
    delay: props.delay,
    closeDelay: props.closeDelay,
    onOpenChange: root.setOpen,
  }));
  const child = createChildElement(
    () => props.children,
    trigger.ref,
    () => dropdownTriggerAttrs({ id: root.id, open: root.open(), disabled: disabled(), size: root.size() }),
  );
  return <>{child.content()}</>;
}

export type DropdownContentProps = JSX.HTMLAttributes<HTMLDivElement> & DropdownContentOptions;

export function DropdownContent(props: DropdownContentProps): JSX.Element {
  const root = useMenu();
  const substrate = useContext(SurfaceContext);
  const [local, rest] = splitProps(props, [
    "multiple",
    "side",
    "align",
    "sideOffset",
    "collisionBoundary",
    "collisionPadding",
    "width",
  ]);
  const popup = createMenuPopup(root, () => ({
    multiple: local.multiple,
    side: local.side,
    align: local.align,
    sideOffset: local.sideOffset,
    collisionBoundary: local.collisionBoundary,
    collisionPadding: local.collisionPadding,
    width: local.width,
  }));
  return (
    <MenuPopup
      {...rest}
      popup={popup}
      multiple={local.multiple}
      attrs={dropdownContentAttrs({ id: root.id, size: root.size(), substrate: substrate() })}
    />
  );
}

export type DropdownSubProps = DropdownSubOptions & {
  children?: JSX.Element;
};

export function DropdownSub(props: DropdownSubProps): JSX.Element {
  const list = useMenuList();
  const [open, setOpen] = createControllable(
    () => props.open,
    props.defaultOpen ?? false,
    (next) => props.onOpenChange?.(next),
  );
  const context: MenuContextValue = {
    menu: createDropdownMenu(list.menu),
    open,
    setOpen,
    id: createUniqueId(),
    size: list.size,
    disabled: () => false,
    query: {},
  };
  return <MenuContext.Provider value={context}>{props.children}</MenuContext.Provider>;
}

export type DropdownSubTriggerProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "children"> &
  DropdownSubTriggerOptions & {
    icon?: JSX.Element;
  };

export function DropdownSubTrigger(props: DropdownSubTriggerProps): JSX.Element {
  const sub = useMenu();
  const [local, rest] = splitProps(props, ["value", "label", "disabled"]);
  const behavior = createBehavior(dropdownSubTriggerBehavior, () => ({
    menu: sub.menu,
    open: sub.open(),
    disabled: local.disabled,
    onOpenChange: sub.setOpen,
  }));
  return (
    <MenuRow
      {...rest}
      label={local.label}
      behaviorRef={behavior.ref}
      row={dropdownSubTriggerAttrs({
        id: sub.id,
        open: sub.open(),
        value: local.value,
        label: local.label,
        disabled: local.disabled,
      })}
    >
      <span data-part="chevron" aria-hidden="true">
        <Icon glyph={chevronRight} />
      </span>
    </MenuRow>
  );
}

export type DropdownSubContentProps = JSX.HTMLAttributes<HTMLDivElement> & DropdownSubContentOptions;

export function DropdownSubContent(props: DropdownSubContentProps): JSX.Element {
  const sub = useMenu();
  const substrate = useContext(SurfaceContext);
  const [local, rest] = splitProps(props, ["multiple", "sideOffset", "alignOffset", "width"]);
  const popup = createMenuPopup(sub, () => ({
    multiple: local.multiple,
    sideOffset: local.sideOffset,
    alignOffset: local.alignOffset,
    width: local.width,
  }));
  return (
    <MenuPopup
      {...rest}
      sub
      popup={popup}
      multiple={local.multiple}
      attrs={dropdownSubContentAttrs({ id: sub.id, size: sub.size(), substrate: substrate() })}
    />
  );
}

export type DropdownSearchProps = JSX.HTMLAttributes<HTMLDivElement> & DropdownSearchOptions;

export function DropdownSearch(props: DropdownSearchProps): JSX.Element {
  const list = useMenuList();
  const [local, rest] = splitProps(props, [
    "value",
    "defaultValue",
    "onValueChange",
    "placeholder",
    "autoFocus",
    "clearOnClose",
    "class",
    "ref",
  ]);
  const [value, setValue] = createControllable(
    () => local.value,
    list.query.value ?? local.defaultValue ?? "",
    (next) => {
      list.query.value = next;
      local.onValueChange?.(next);
    },
  );
  const band = createBehavior(dropdownSearchBehavior, () => ({
    open: list.open?.(),
    value: value(),
    clearOnClose: local.clearOnClose,
    onValueChange: setValue,
  }));
  createMenuBand(
    <div
      {...rest}
      {...domAttrs(dropdownSearchAttrs())}
      class={local.class}
      ref={mergeRefs(band.ref, local.ref)}
    >
      <Icon glyph={search} />
      <input
        type="text"
        {...domAttrs(dropdownSearchInputAttrs({ placeholder: local.placeholder, autoFocus: local.autoFocus }))}
        value={value()}
        placeholder={local.placeholder ?? "Search…"}
        autocomplete="off"
        autocorrect="off"
        autocapitalize="off"
        spellcheck={false}
        onInput={(event) => setValue(event.currentTarget.value)}
      />
    </div>,
  );
  return undefined;
}

export type DropdownEmptyProps = JSX.HTMLAttributes<HTMLDivElement>;

export function DropdownEmpty(props: DropdownEmptyProps): JSX.Element {
  return <div {...props} {...domAttrs(dropdownEmptyAttrs())} />;
}

export type DropdownLabelProps = JSX.HTMLAttributes<HTMLDivElement>;

export function DropdownLabel(props: DropdownLabelProps): JSX.Element {
  return <div {...props} {...domAttrs(dropdownLabelAttrs())} />;
}

export type DropdownSeparatorProps = JSX.HTMLAttributes<HTMLDivElement>;

export function DropdownSeparator(props: DropdownSeparatorProps): JSX.Element {
  return <div {...props} {...domAttrs(dropdownSeparatorAttrs())} />;
}
