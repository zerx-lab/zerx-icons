import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/button.css";
import "@zerx-ui/core/styles/toolbar.css";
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
  Children,
  cloneElement,
  createContext,
  useContext,
  type ComponentPropsWithRef,
  type MouseEvent,
  type ReactElement,
  type ReactNode,
} from "react";
import { Slot, reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";
import { Button, type ButtonProps } from "./button.tsx";
import { Tooltip, TooltipGroup } from "./tooltip.tsx";

export type { ToolbarGroupType, ToolbarOrientation, ToolbarVariant } from "@zerx-ui/core/toolbar";

interface ToolbarValue {
  orientation: ToolbarOrientation;
  tooltipSide: NonNullable<ToolbarOptions["tooltipSide"]>;
}

interface GroupValue {
  type: ToolbarGroupType;
  values: readonly string[];
  toggle: (value: string) => void;
}

const ToolbarContext = createContext<ToolbarValue>({ orientation: "horizontal", tooltipSide: "top" });
const GroupContext = createContext<GroupValue | null>(null);

export type ToolbarProps = ComponentPropsWithRef<"div"> & ToolbarOptions;

export function Toolbar({
  label,
  orientation = "horizontal",
  loop = true,
  variant,
  size,
  tooltipSide,
  className,
  children,
  ref,
  ...props
}: ToolbarProps): ReactNode {
  const [behaviorRef] = useBehavior(toolbarBehavior, { orientation, loop });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(toolbarAttrs({ label, orientation, variant, size }));
  return (
    <ToolbarContext value={{ orientation, tooltipSide: tooltipSide ?? (orientation === "vertical" ? "right" : "top") }}>
      <TooltipGroup>
        <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
          <div data-part="highlight" aria-hidden="true" />
          {children}
        </div>
      </TooltipGroup>
    </ToolbarContext>
  );
}

export interface ToolbarButtonProps
  extends Omit<ButtonProps, "size" | "variant" | "label" | "href" | "external"> {
  /** 给了即为图标按钮:可访问名称与 tooltip,children 放图标。 */
  label?: string;
  asChild?: boolean;
}

export function ToolbarButton({
  label,
  shortcut,
  asChild = false,
  leadingIcon,
  className,
  children,
  ref,
  ...props
}: ToolbarButtonProps): ReactNode {
  const { tooltipSide } = useContext(ToolbarContext);
  const item = {
    ...props,
    ...reactProps(toolbarItemAttrs()),
    className,
  };
  let element: ReactElement;
  if (asChild) {
    element = (
      <ToolbarSlot {...item} label={label} ref={ref}>
        {children as ReactElement<{ children?: ReactNode }>}
      </ToolbarSlot>
    );
  } else if (label !== undefined) {
    element = (
      <Button {...item} variant="ghost" label={label} data-icon-only="" leadingIcon={children} ref={ref} />
    );
  } else {
    element = (
      <Button {...item} variant="ghost" leadingIcon={leadingIcon} shortcut={shortcut} ref={ref}>
        {children}
      </Button>
    );
  }
  if (label === undefined) return element;
  return (
    // 同时是下拉触发器时,菜单打开期间不叠 tooltip。
    <Tooltip
      content={label}
      shortcut={shortcut}
      side={tooltipSide}
      open={props["aria-expanded"] === "true" || props["aria-expanded"] === true ? false : undefined}
    >
      {element}
    </Tooltip>
  );
}

/** `asChild`:唯一子元素(如链接)当工具栏项,外观与按钮相同。 */
function ToolbarSlot({
  label,
  disabled,
  loading,
  active,
  trailingIcon,
  className,
  children,
  ref,
  ...props
}: Omit<ToolbarButtonProps, "children"> & { children: ReactElement<{ children?: ReactNode }> }): ReactNode {
  const child = Children.only(children);
  const attrs = reactProps(buttonAttrs({ variant: "ghost", disabled, loading, active, label }));
  const [pressRef] = useBehavior(buttonBehavior, { disabled, loading });
  const rootRef = useMergedRefs<HTMLElement>(pressRef, ref);
  return (
    <Slot
      {...props}
      {...attrs}
      data-icon-only={label === undefined ? undefined : ""}
      aria-disabled={disabled ? "true" : undefined}
      className={cx(attrs.className, className)}
      ref={rootRef}
    >
      {cloneElement(child, {
        children: (
          <>
            <span data-part="surface" aria-hidden="true" />
            <span data-part="content">
              {label === undefined ? (
                <span data-part="label">{child.props.children}</span>
              ) : (
                <span data-part="icon">{child.props.children}</span>
              )}
              {trailingIcon && (
                <span data-part="trailing-icon" aria-hidden="true">
                  {trailingIcon}
                </span>
              )}
            </span>
          </>
        ),
      })}
    </Slot>
  );
}

export type ToolbarToggleProps = Omit<ToolbarButtonProps, "value" | "asChild" | "active"> & ToolbarToggleOptions;

export function ToolbarToggle({
  pressed,
  defaultPressed = false,
  onPressedChange,
  value,
  onClick,
  ...props
}: ToolbarToggleProps): ReactNode {
  const group = useContext(GroupContext);
  const [own, setOwn] = useControllable(pressed, defaultPressed, onPressedChange);
  const grouped = group && value !== undefined ? group : null;
  const on = grouped ? grouped.values.includes(value as string) : own;
  function handleClick(event: MouseEvent<HTMLElement>): void {
    onClick?.(event);
    if (event.defaultPrevented) return;
    if (grouped) grouped.toggle(value as string);
    else setOwn(!on);
  }
  return (
    <ToolbarButton
      {...props}
      {...reactProps(toolbarToggleAttrs({ type: grouped?.type, pressed: on }))}
      active={on}
      onClick={handleClick}
    />
  );
}

export type ToolbarGroupProps = Omit<ComponentPropsWithRef<"div">, "defaultValue"> & ToolbarGroupOptions;

export function ToolbarGroup({
  type,
  value,
  defaultValue,
  onValueChange,
  label,
  children,
  ...props
}: ToolbarGroupProps): ReactNode {
  const [values, setValues] = useControllable<readonly string[]>(
    value === undefined ? undefined : accordionValues(value),
    accordionValues(defaultValue),
    (next) => onValueChange?.(type === "single" ? (next[0] ?? "") : [...next]),
  );
  const context: GroupValue | null = type
    ? {
        type,
        values,
        toggle: (item) => {
          const next = toolbarGroupToggle(values, item, type);
          if (next) setValues(next);
        },
      }
    : null;
  return (
    <GroupContext value={context}>
      <div {...props} {...reactProps(toolbarGroupAttrs({ type, label }))}>
        {children}
      </div>
    </GroupContext>
  );
}

export function ToolbarSeparator(props: ComponentPropsWithRef<"div">): ReactNode {
  const { orientation } = useContext(ToolbarContext);
  return <div {...props} {...reactProps(toolbarSeparatorAttrs({ orientation }))} />;
}
