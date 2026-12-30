import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/select.css";
import { cx } from "@zerx-ui/core/attrs";
import { chevronDown } from "@zerx-ui/core/glyphs";
import {
  menuCheckPath,
  menuFormBehavior,
  menuItemBehavior,
  menuLabelAttrs,
  menuNativeAttrs,
  menuOptionAttrs,
  menuSeparatorAttrs,
} from "@zerx-ui/core/menu";
import {
  selectContentAttrs,
  selectContentBehavior,
  selectErrorAttrs,
  selectFieldAttrs,
  selectGroupAttrs,
  selectPlaceholder,
  selectTriggerAttrs,
  selectTriggerBehavior,
  type SelectItemData,
  type SelectSize,
  type SelectVariant,
} from "@zerx-ui/core/select";
import {
  Children,
  createContext,
  isValidElement,
  useContext,
  useId,
  type ButtonHTMLAttributes,
  type ComponentPropsWithRef,
  type ReactNode,
  type Ref,
} from "react";
import { reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import { MenuContext, MenuPopup, useCreateMenuRoot, useMenuRoot } from "./menu.tsx";

export type { SelectSize, SelectVariant } from "@zerx-ui/core/select";

interface SelectState {
  value: string;
  setValue: (value: string) => void;
  initial: string;
  items: SelectItemData<ReactNode>[];
  name: string | undefined;
  required: boolean;
}

const SelectContext = createContext<SelectState | null>(null);

function useSelect(): SelectState {
  const context = useContext(SelectContext);
  if (!context) throw new Error("Select 的部件要放在 <Select> 里");
  return context;
}

/** 弹层没打开过也要有全部选项:直接从元素树里读 `SelectItem` 的属性。 */
function collectItems(node: ReactNode, into: SelectItemData<ReactNode>[]): void {
  Children.forEach(node, (child) => {
    if (!isValidElement<SelectItemProps>(child)) return;
    if (child.type === SelectItem) {
      const { value, label, icon, disabled } = child.props;
      into.push({ value, label, icon, disabled });
    } else collectItems(child.props.children, into);
  });
}

export interface SelectProps {
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  disabled?: boolean;
  name?: string;
  required?: boolean;
  size?: SelectSize;
  children?: ReactNode;
}

export function Select({
  value,
  defaultValue = "",
  onValueChange,
  name,
  required = false,
  children,
  ...options
}: SelectProps): ReactNode {
  const root = useCreateMenuRoot(options);
  const [current, setValue] = useControllable(value, defaultValue, onValueChange);
  const items: SelectItemData<ReactNode>[] = [];
  collectItems(children, items);
  return (
    <MenuContext value={root}>
      <SelectContext value={{ value: current, setValue, initial: defaultValue, items, name, required }}>
        {children}
      </SelectContext>
    </MenuContext>
  );
}

export interface SelectTriggerProps
  extends Omit<ButtonHTMLAttributes<HTMLButtonElement>, "value" | "type" | "children"> {
  variant?: SelectVariant;
  icon?: ReactNode;
  placeholder?: string;
  error?: string;
  ref?: Ref<HTMLButtonElement>;
}

export function SelectTrigger({
  variant,
  icon,
  placeholder = selectPlaceholder,
  error,
  disabled,
  className,
  style,
  ref,
  id,
  ...props
}: SelectTriggerProps): ReactNode {
  const root = useMenuRoot();
  const select = useSelect();
  const off = root.disabled || disabled === true;
  const picked = select.items.find((item) => item.value === select.value);
  const [behaviorRef] = useBehavior(selectTriggerBehavior, {
    menu: root.menu,
    open: root.open,
    disabled: off,
    value: select.value,
    items: select.items,
    onOpenChange: root.setOpen,
    onValueChange: select.setValue,
  });
  const rootRef = useMergedRefs<HTMLButtonElement>(behaviorRef, ref);
  const attrs = reactProps(
    selectTriggerAttrs({
      id: root.id,
      open: root.open,
      disabled: off,
      required: select.required,
      variant,
      invalid: Boolean(error),
      empty: !picked,
      triggerId: id,
    }),
  );
  const field = reactProps(selectFieldAttrs({ size: root.size }));
  const shownIcon = picked?.icon ?? icon;

  return (
    <div {...field} className={cx(field.className, className)} style={style}>
      <button {...props} {...attrs} ref={rootRef}>
        {Boolean(shownIcon) && (
          <span data-part="icon" aria-hidden="true">
            {shownIcon}
          </span>
        )}
        <span data-part="value">{picked?.label ?? placeholder}</span>
        <span data-part="chevron" aria-hidden="true">
          <Icon glyph={chevronDown} strokeWidth={2} />
        </span>
      </button>
      {(select.name !== undefined || select.required) && <SelectNative disabled={off} />}
      {error && <span {...reactProps(selectErrorAttrs(root.id))}>{error}</span>}
    </div>
  );
}

/** 参与原生表单与校验的隐藏控件。 */
function SelectNative({ disabled }: { disabled: boolean }): ReactNode {
  const { menu } = useMenuRoot();
  const { value, setValue, initial, name, required } = useSelect();
  const [ref] = useBehavior(menuFormBehavior, {
    focusTarget: () => menu.anchor as HTMLElement | null,
    onReset: () => setValue(initial),
  });
  return (
    <select
      {...reactProps(menuNativeAttrs())}
      ref={ref}
      name={name}
      required={required}
      disabled={disabled}
      value={value}
      onChange={(event) => setValue(event.target.value)}
    >
      <option value="" />
      {value && <option value={value} />}
    </select>
  );
}

export type SelectContentProps = ComponentPropsWithRef<"div">;

export function SelectContent(props: SelectContentProps): ReactNode {
  const root = useMenuRoot();
  return (
    <MenuPopup
      {...props}
      menu={root.menu}
      id={root.id}
      open={root.open}
      onOpenChange={root.setOpen}
      size={root.size}
      popupAttrs={selectContentAttrs}
      behavior={selectContentBehavior}
      config={{}}
      focusRing
    />
  );
}

export interface SelectItemProps extends Omit<ComponentPropsWithRef<"div">, "children"> {
  value: string;
  label: string;
  icon?: ReactNode;
  disabled?: boolean;
  children?: never;
}

export function SelectItem({ value, label, icon, disabled, ref, ...props }: SelectItemProps): ReactNode {
  const select = useSelect();
  const [behaviorRef] = useBehavior(menuItemBehavior, { onSelect: () => select.setValue(value) });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(menuOptionAttrs({ value, label, disabled, selected: select.value === value }));
  return (
    <div {...props} {...attrs} ref={rootRef}>
      {Boolean(icon) && (
        <span data-part="icon" aria-hidden="true">
          {icon}
        </span>
      )}
      <span data-part="text">{label}</span>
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
    </div>
  );
}

/** 分组标题的 id:分组给,标题用。 */
const GroupContext = createContext<string | undefined>(undefined);

export type SelectGroupProps = ComponentPropsWithRef<"div">;

export function SelectGroup(props: SelectGroupProps): ReactNode {
  const id = useId();
  return (
    <GroupContext value={id}>
      <div {...props} {...reactProps(selectGroupAttrs(id))} />
    </GroupContext>
  );
}

export type SelectLabelProps = ComponentPropsWithRef<"div">;

export function SelectLabel(props: SelectLabelProps): ReactNode {
  const id = useContext(GroupContext);
  return <div id={id} {...props} {...reactProps(menuLabelAttrs())} />;
}

export type SelectSeparatorProps = ComponentPropsWithRef<"div">;

export function SelectSeparator(props: SelectSeparatorProps): ReactNode {
  return <div {...props} {...reactProps(menuSeparatorAttrs())} />;
}
