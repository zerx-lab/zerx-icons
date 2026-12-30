import { accordionValues } from "@zerx-ui/core/accordion";
import { cx } from "@zerx-ui/core/attrs";
import { buttonAttrs, buttonBehavior } from "@zerx-ui/core/button";
import {
  toolbarAttrs,
  toolbarBehavior,
  toolbarGroupAttrs,
  toolbarGroupToggle,
  toolbarItemAttrs,
  toolbarSeparatorAttrs,
  toolbarToggleAttrs,
  type ToolbarGroupOptions,
  type ToolbarGroupType,
  type ToolbarOptions,
  type ToolbarOrientation,
  type ToolbarToggleOptions,
} from "@zerx-ui/core/toolbar";
import {
  children,
  createContext,
  mergeProps,
  Show,
  splitProps,
  useContext,
  type Accessor,
  type JSX,
} from "solid-js";
import { callHandler, createBehavior, createControllable, domAttrs, mergeRefs, type SlotProps } from "./adapter.ts";
import { Button, type ButtonProps } from "./button.tsx";
import { MenuContext } from "./menu.tsx";
import { Tooltip, TooltipGroup } from "./tooltip.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/button.css";
import "@zerx-ui/core/styles/toolbar.css";

export type { ToolbarGroupType, ToolbarOrientation, ToolbarVariant } from "@zerx-ui/core/toolbar";

interface ToolbarValue {
  orientation: Accessor<ToolbarOrientation>;
  tooltipSide: Accessor<NonNullable<ToolbarOptions["tooltipSide"]>>;
}

interface GroupValue {
  type: Accessor<ToolbarGroupType | undefined>;
  values: Accessor<readonly string[]>;
  toggle: (value: string) => void;
}

const OUTSIDE: ToolbarValue = { orientation: () => "horizontal", tooltipSide: () => "top" };
const ToolbarContext = createContext(OUTSIDE);
const GroupContext = createContext<GroupValue>();

export type ToolbarProps = JSX.HTMLAttributes<HTMLDivElement> & ToolbarOptions;

export function Toolbar(props: ToolbarProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "label",
    "orientation",
    "loop",
    "variant",
    "size",
    "tooltipSide",
    "class",
    "children",
    "ref",
  ]);
  const orientation = () => local.orientation ?? "horizontal";
  const behavior = createBehavior(toolbarBehavior, () => ({ orientation: orientation(), loop: local.loop ?? true }));
  const context: ToolbarValue = {
    orientation,
    tooltipSide: () => local.tooltipSide ?? (orientation() === "vertical" ? "right" : "top"),
  };

  return (
    <ToolbarContext.Provider value={context}>
      <TooltipGroup>
        <div
          {...rest}
          {...domAttrs(
            toolbarAttrs({
              label: local.label,
              orientation: orientation(),
              variant: local.variant,
              size: local.size,
            }),
          )}
          class={cx("zx-toolbar", local.class)}
          ref={mergeRefs(behavior.ref, local.ref)}
        >
          <div data-part="highlight" aria-hidden="true" />
          {local.children}
        </div>
      </TooltipGroup>
    </ToolbarContext.Provider>
  );
}

export type ToolbarButtonProps = Omit<ButtonProps, "size" | "variant" | "label" | "href" | "external"> & {
  /** 给了即为图标按钮:可访问名称与 tooltip,children 放图标。 */
  label?: string;
  /** 不渲染按钮,把属性(含内容 `children`)交给这个函数返回的元素:`asChild={(props) => <a {...props} href="#" />}`。 */
  asChild?: (props: SlotProps) => JSX.Element;
};

export function ToolbarButton(props: ToolbarButtonProps): JSX.Element {
  const toolbar = useContext(ToolbarContext);
  const menu = useContext(MenuContext);
  const [local, rest] = splitProps(props, ["label", "shortcut", "asChild", "leadingIcon", "class", "children"]);
  const item = mergeProps(rest, domAttrs(toolbarItemAttrs()) as JSX.HTMLAttributes<HTMLElement>, {
    get class() {
      return local.class;
    },
  });
  const element = local.asChild ? (
    <ToolbarSlot {...item} label={local.label} asChild={local.asChild}>
      {local.children}
    </ToolbarSlot>
  ) : (
    <Button
      {...item}
      variant="ghost"
      label={local.label}
      data-icon-only={local.label === undefined ? undefined : ""}
      leadingIcon={local.label === undefined ? local.leadingIcon : local.children}
      shortcut={local.label === undefined ? local.shortcut : undefined}
    >
      {local.label === undefined ? local.children : undefined}
    </Button>
  );
  // 同时是下拉触发器时,菜单打开期间不叠 tooltip。
  const expanded = () => rest["aria-expanded"] === true || rest["aria-expanded"] === "true" || menu?.open();

  return (
    <Show when={local.label !== undefined} fallback={element}>
      <Tooltip
        content={local.label}
        shortcut={local.shortcut}
        side={toolbar.tooltipSide()}
        open={expanded() ? false : undefined}
      >
        {element}
      </Tooltip>
    </Show>
  );
}

/** `asChild`:渲染函数返回的元素(如链接)当工具栏项,外观与按钮相同。 */
function ToolbarSlot(props: ToolbarButtonProps & { asChild: (props: SlotProps) => JSX.Element }): JSX.Element {
  const [local, rest] = splitProps(props, [
    "asChild",
    "label",
    "disabled",
    "loading",
    "active",
    "trailingIcon",
    "class",
    "children",
    "ref",
  ]);
  const attrs = () =>
    domAttrs(
      buttonAttrs({
        variant: "ghost",
        disabled: local.disabled,
        loading: local.loading,
        active: local.active,
        label: local.label,
      }),
    );
  const press = createBehavior(buttonBehavior, () => ({ disabled: local.disabled, loading: local.loading }));
  const trailing = children(() => local.trailingIcon);
  const content = (
    <>
      <span data-part="surface" aria-hidden="true" />
      <span data-part="content">
        <span data-part={local.label === undefined ? "label" : "icon"}>{local.children}</span>
        <Show when={trailing()}>
          <span data-part="trailing-icon" aria-hidden="true">
            {trailing()}
          </span>
        </Show>
      </span>
    </>
  );
  const merged = mergeProps(rest, attrs, {
    get "data-icon-only"() {
      return local.label === undefined ? undefined : "";
    },
    get "aria-disabled"() {
      return local.disabled ? "true" : undefined;
    },
    get class() {
      return cx(attrs().class, local.class);
    },
    ref: mergeRefs(press.ref, local.ref as ((node: HTMLElement) => void) | undefined),
    children: content,
  });
  return local.asChild(merged as SlotProps);
}

export type ToolbarToggleProps = Omit<ToolbarButtonProps, "value" | "asChild" | "active"> & ToolbarToggleOptions;

export function ToolbarToggle(props: ToolbarToggleProps): JSX.Element {
  const group = useContext(GroupContext);
  const [local, rest] = splitProps(props, ["pressed", "defaultPressed", "onPressedChange", "value", "onClick"]);
  const [own, setOwn] = createControllable(
    () => local.pressed,
    local.defaultPressed ?? false,
    (next) => local.onPressedChange?.(next),
  );
  const grouped = () => (local.value !== undefined && group?.type() ? group : undefined);
  const pressed = () => grouped()?.values().includes(local.value!) ?? own();
  const handleClick: JSX.EventHandler<HTMLElement, MouseEvent> = (event) => {
    callHandler(local.onClick, event);
    if (event.defaultPrevented) return;
    const current = grouped();
    if (current) current.toggle(local.value!);
    else setOwn(!pressed());
  };
  return (
    <ToolbarButton
      {...rest}
      {...(domAttrs(toolbarToggleAttrs({ type: grouped()?.type(), pressed: pressed() })) as JSX.HTMLAttributes<HTMLElement>)}
      active={pressed()}
      onClick={handleClick}
    />
  );
}

export type ToolbarGroupProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "onChange"> & ToolbarGroupOptions;

export function ToolbarGroup(props: ToolbarGroupProps): JSX.Element {
  const [local, rest] = splitProps(props, ["type", "value", "defaultValue", "onValueChange", "label", "children"]);
  const [values, setValues] = createControllable<readonly string[]>(
    () => (local.value === undefined ? undefined : accordionValues(local.value)),
    accordionValues(local.defaultValue),
    (next) => local.onValueChange?.(local.type === "single" ? (next[0] ?? "") : [...next]),
  );
  const context: GroupValue = {
    type: () => local.type,
    values,
    toggle: (value) => {
      if (!local.type) return;
      const next = toolbarGroupToggle(values(), value, local.type);
      if (next) setValues(next);
    },
  };
  return (
    <GroupContext.Provider value={context}>
      <div {...rest} {...domAttrs(toolbarGroupAttrs({ type: local.type, label: local.label }))}>
        {local.children}
      </div>
    </GroupContext.Provider>
  );
}

export function ToolbarSeparator(props: JSX.HTMLAttributes<HTMLDivElement>): JSX.Element {
  const toolbar = useContext(ToolbarContext);
  return <div {...props} {...domAttrs(toolbarSeparatorAttrs({ orientation: toolbar.orientation() }))} />;
}
