import { cx } from "@zerx-ui/core/attrs";
import { chevronDown } from "@zerx-ui/core/glyphs";
import {
  createMenu,
  menuCheckPath,
  menuItemBehavior,
  menuLabelAttrs,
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
  children,
  createContext,
  createMemo,
  createSignal,
  createUniqueId,
  onCleanup,
  Show,
  splitProps,
  useContext,
  type Accessor,
  type JSX,
} from "solid-js";
import { createBehavior, createControllable, domAttrs, mergeRefs, SurfaceContext } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import { createMenuPopup, createMenuRoot, MenuContext, MenuNative, MenuPopup, useMenu } from "./menu.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/select.css";

export type { SelectSize, SelectVariant } from "@zerx-ui/core/select";

interface SelectState {
  value: Accessor<string>;
  setValue: (value: string) => void;
  initial: string;
  items: Accessor<SelectItemData<JSX.Element>[]>;
  /** `SelectContent` 交出收集到的选项。 */
  setSource: (source: Accessor<unknown[]> | undefined) => void;
  name: Accessor<string | undefined>;
  required: Accessor<boolean>;
}

const SelectContext = createContext<SelectState>();

function useSelect(): SelectState {
  const context = useContext(SelectContext);
  if (!context) throw new Error("Select 的部件要放在 <Select> 里");
  return context;
}

/**
 * 弹层没打开过也要有全部选项:`SelectContent` 在这个上下文里另外解析一遍子节点,
 * `SelectItem` 返回数据而不是节点,分组直接返回自己的子节点。顺序就是书写顺序。
 */
const CollectContext = createContext(false);

/** 读取时才取 props,保持响应式;`icon` 每读一次新建一份节点。 */
class CollectedItem implements SelectItemData<JSX.Element> {
  private readonly props: SelectItemProps;
  constructor(props: SelectItemProps) {
    this.props = props;
  }
  get value(): string {
    return this.props.value;
  }
  get label(): string {
    return this.props.label;
  }
  get icon(): JSX.Element {
    return this.props.icon;
  }
  get disabled(): boolean | undefined {
    return this.props.disabled;
  }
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
  children?: JSX.Element;
}

export function Select(props: SelectProps): JSX.Element {
  const root = createMenuRoot(createMenu(), props);
  const initial = props.defaultValue ?? "";
  const [value, setValue] = createControllable(
    () => props.value,
    initial,
    (next) => props.onValueChange?.(next),
  );
  const [source, setSource] = createSignal<Accessor<unknown[]>>();
  const items = createMemo(() => (source()?.() ?? []).filter((item) => item instanceof CollectedItem));
  const state: SelectState = {
    value,
    setValue,
    initial,
    items,
    setSource: (next) => setSource(() => next),
    name: () => props.name,
    required: () => props.required ?? false,
  };
  return (
    <MenuContext.Provider value={root}>
      <SelectContext.Provider value={state}>{props.children}</SelectContext.Provider>
    </MenuContext.Provider>
  );
}

export type SelectTriggerProps = Omit<JSX.ButtonHTMLAttributes<HTMLButtonElement>, "value" | "type" | "children" | "style"> & {
  variant?: SelectVariant;
  icon?: JSX.Element;
  placeholder?: string;
  error?: string | undefined;
  /** 落在外层字段上。 */
  style?: JSX.CSSProperties | string;
};

export function SelectTrigger(props: SelectTriggerProps): JSX.Element {
  const root = useMenu();
  const select = useSelect();
  const [local, rest] = splitProps(props, [
    "variant",
    "icon",
    "placeholder",
    "error",
    "disabled",
    "class",
    "style",
    "ref",
    "id",
  ]);
  const off = () => root.disabled() || local.disabled === true;
  const picked = createMemo(() => select.items().find((item) => item.value === select.value()));
  const behavior = createBehavior(selectTriggerBehavior, () => ({
    menu: root.menu,
    open: root.open(),
    disabled: off(),
    value: select.value(),
    items: select.items(),
    onOpenChange: root.setOpen,
    onValueChange: select.setValue,
  }));
  const icon = children(() => picked()?.icon ?? local.icon);
  const field = () => selectFieldAttrs({ size: root.size() });

  return (
    <div {...domAttrs(field())} class={cx(field().class, local.class)} style={local.style}>
      <button
        {...rest}
        {...domAttrs(
          selectTriggerAttrs({
            id: root.id,
            open: root.open(),
            disabled: off(),
            required: select.required(),
            variant: local.variant,
            invalid: Boolean(local.error),
            empty: !picked(),
            triggerId: local.id,
          }),
        )}
        ref={mergeRefs(behavior.ref, local.ref)}
      >
        <Show when={icon()}>
          <span data-part="icon" aria-hidden="true">
            {icon()}
          </span>
        </Show>
        <span data-part="value">{picked()?.label ?? local.placeholder ?? selectPlaceholder}</span>
        <span data-part="chevron" aria-hidden="true">
          <Icon glyph={chevronDown} strokeWidth={2} />
        </span>
      </button>
      <Show when={select.name() !== undefined || select.required()}>
        <MenuNative
          values={select.value() ? [select.value()] : []}
          name={select.name()}
          required={select.required()}
          disabled={off()}
          focusTarget={() => root.menu.anchor as HTMLElement | null}
          onValuesChange={(values) => select.setValue(values[0] ?? "")}
          onReset={() => select.setValue(select.initial)}
        />
      </Show>
      <Show when={local.error}>
        <span {...domAttrs(selectErrorAttrs(root.id))}>{local.error}</span>
      </Show>
    </div>
  );
}

export type SelectContentProps = JSX.HTMLAttributes<HTMLDivElement>;

export function SelectContent(props: SelectContentProps): JSX.Element {
  const root = useMenu();
  const select = useSelect();
  const substrate = useContext(SurfaceContext);
  const collected = children(() => (
    <CollectContext.Provider value={true}>{props.children}</CollectContext.Provider>
  ));
  select.setSource(() => collected.toArray());
  onCleanup(() => select.setSource(undefined));
  const popup = createMenuPopup(root, () => ({}), selectContentBehavior);
  return (
    <MenuPopup
      {...props}
      popup={popup}
      attrs={selectContentAttrs({ id: root.id, size: root.size(), substrate: substrate() })}
      focusRing
    />
  );
}

export type SelectItemProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "children"> & {
  value: string;
  label: string;
  icon?: JSX.Element;
  disabled?: boolean;
};

export function SelectItem(props: SelectItemProps): JSX.Element {
  if (useContext(CollectContext)) return new CollectedItem(props) as unknown as JSX.Element;
  const select = useSelect();
  const [local, rest] = splitProps(props, ["value", "label", "icon", "disabled", "ref"]);
  const behavior = createBehavior(menuItemBehavior, () => ({ onSelect: () => select.setValue(local.value) }));
  const icon = children(() => local.icon);
  return (
    <div
      {...rest}
      {...domAttrs(
        menuOptionAttrs({
          value: local.value,
          label: local.label,
          disabled: local.disabled,
          selected: select.value() === local.value,
        }),
      )}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <Show when={icon()}>
        <span data-part="icon" aria-hidden="true">
          {icon()}
        </span>
      </Show>
      <span data-part="text">{local.label}</span>
      <span data-part="check" aria-hidden="true">
        <svg
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d={menuCheckPath} pathLength="1" />
        </svg>
      </span>
    </div>
  );
}

/** 分组标题的 id:分组给,标题用。 */
const GroupContext = createContext<string>();

export type SelectGroupProps = JSX.HTMLAttributes<HTMLDivElement>;

export function SelectGroup(props: SelectGroupProps): JSX.Element {
  if (useContext(CollectContext)) return props.children;
  const id = createUniqueId();
  return (
    <GroupContext.Provider value={id}>
      <div {...props} {...domAttrs(selectGroupAttrs(id))} />
    </GroupContext.Provider>
  );
}

export type SelectLabelProps = JSX.HTMLAttributes<HTMLDivElement>;

export function SelectLabel(props: SelectLabelProps): JSX.Element {
  if (useContext(CollectContext)) return undefined;
  const id = useContext(GroupContext);
  return <div id={id} {...props} {...domAttrs(menuLabelAttrs())} />;
}

export type SelectSeparatorProps = JSX.HTMLAttributes<HTMLDivElement>;

export function SelectSeparator(props: SelectSeparatorProps): JSX.Element {
  if (useContext(CollectContext)) return undefined;
  return <div {...props} {...domAttrs(menuSeparatorAttrs())} />;
}
