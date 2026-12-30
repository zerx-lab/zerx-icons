import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/combobox.css";
import { cx } from "@zerx-ui/core/attrs";
import {
  comboboxChipAttrs,
  comboboxChipRemoveAttrs,
  comboboxChipsBehavior,
  comboboxClearAttrs,
  comboboxContentAttrs,
  comboboxContentBehavior,
  comboboxControlAttrs,
  comboboxErrorAttrs,
  comboboxFieldAttrs,
  comboboxFieldBehavior,
  comboboxInputAttrs,
  comboboxListAttrs,
  comboboxPick,
  comboboxPlaceholder,
  comboboxRows,
  comboboxSelection,
  comboboxText,
  comboboxToggleAttrs,
  createListController,
  normalizeItems,
  type ComboboxRows,
  type ComboboxSize,
  type ComboboxVariant,
  type ListController,
  type ListItemData,
} from "@zerx-ui/core/combobox";
import { chevronDown, close, plus } from "@zerx-ui/core/glyphs";
import {
  createItemLabel,
  menuCheckPath,
  menuEmptyAttrs,
  menuFormBehavior,
  menuItemBehavior,
  menuNativeAttrs,
  menuOptionAttrs,
} from "@zerx-ui/core/menu";
import {
  createContext,
  Fragment,
  useContext,
  useId,
  useMemo,
  useState,
  type ComponentPropsWithRef,
  type InputHTMLAttributes,
  type ReactNode,
  type Ref,
} from "react";
import { reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import { Input } from "./input.tsx";
import { MenuPopup, useCreateMenuRoot, useHeldWhileClosed, type MenuPopupConfig } from "./menu.tsx";

export type { ComboboxSize, ComboboxVariant } from "@zerx-ui/core/combobox";

export type ComboboxItemData = ListItemData<ReactNode>;

/** 新建行的值:私有区字符开头,不与使用者的值冲突。 */
const CREATE = "\uE000create";

interface ComboboxState {
  controller: ListController;
  id: string;
  open: boolean;
  setOpen: (open: boolean) => void;
  size: ComboboxSize | undefined;
  disabled: boolean;
  items: ComboboxItemData[];
  multiple: boolean;
  selected: string[];
  setSelected: (selected: string[]) => void;
  initial: string[];
  /** 正在改的框内文字;`null` 显示选中项标签。 */
  draft: string | null;
  setDraft: (draft: string | null) => void;
  query: string;
  setQuery: (query: string) => void;
  filter: ((item: ComboboxItemData, query: string) => boolean) | undefined;
  onCreate: ((query: string) => ComboboxItemData | void) | undefined;
  createLabel: (query: string) => string;
  hideSelected: boolean;
  name: string | undefined;
  required: boolean;
}

const ComboboxContext = createContext<ComboboxState | null>(null);
const RowsContext = createContext<ComboboxRows<ReactNode> | null>(null);

function useCombobox(): ComboboxState {
  const context = useContext(ComboboxContext);
  if (!context) throw new Error("Combobox 的部件要放在 <Combobox> 里");
  return context;
}

function useRows(): ComboboxRows<ReactNode> {
  const context = useContext(RowsContext);
  if (!context) throw new Error("Combobox 的行和空状态要放在 <ComboboxContent> 里");
  return context;
}

function labelOf(items: readonly ComboboxItemData[], value: string): string {
  return items.find((item) => item.value === value)?.label ?? value;
}

export interface ComboboxProps {
  items: readonly (string | ComboboxItemData)[];
  multiple?: boolean;
  value?: string | string[];
  defaultValue?: string | string[];
  onValueChange?: (value: string | string[]) => void;
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  filter?: (item: ComboboxItemData, query: string) => boolean;
  onCreate?: (query: string) => ComboboxItemData | void;
  createLabel?: (query: string) => string;
  hideSelected?: boolean;
  disabled?: boolean;
  name?: string;
  required?: boolean;
  size?: ComboboxSize;
  children?: ReactNode;
}

export function Combobox({
  items,
  multiple = false,
  value,
  defaultValue,
  onValueChange,
  filter,
  onCreate,
  createLabel = createItemLabel,
  hideSelected = false,
  name,
  required = false,
  children,
  ...options
}: ComboboxProps): ReactNode {
  const root = useCreateMenuRoot(options);
  const [controller] = useState(createListController);
  const [initial] = useState(() => comboboxSelection(defaultValue));
  const [raw, setRaw] = useControllable<string | string[]>(value, defaultValue ?? (multiple ? [] : ""), onValueChange);
  const [draft, setDraft] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const data = useMemo(() => normalizeItems(items), [items]);
  const state: ComboboxState = {
    controller,
    id: root.id,
    open: root.open,
    setOpen: root.setOpen,
    size: root.size,
    disabled: root.disabled,
    items: data,
    multiple,
    selected: comboboxSelection(raw),
    setSelected: (selected) => setRaw(multiple ? selected : (selected[0] ?? "")),
    initial,
    draft,
    setDraft,
    query,
    setQuery,
    filter,
    onCreate,
    createLabel,
    hideSelected,
    name,
    required,
  };
  return <ComboboxContext value={state}>{children}</ComboboxContext>;
}

interface ComboboxFieldProps
  extends Omit<InputHTMLAttributes<HTMLInputElement>, "value" | "defaultValue" | "size" | "type" | "children"> {
  variant?: ComboboxVariant;
  icon?: ReactNode;
  error?: string;
  clearable?: boolean;
  size?: ComboboxSize;
  ref?: Ref<HTMLInputElement>;
}

export type ComboboxInputProps = ComboboxFieldProps;
export type ComboboxChipsProps = ComboboxFieldProps;

export function ComboboxInput(props: ComboboxInputProps): ReactNode {
  return <ComboboxField {...props} chips={false} />;
}

export function ComboboxChips(props: ComboboxChipsProps): ReactNode {
  return <ComboboxField {...props} chips />;
}

function ComboboxField({
  chips,
  variant,
  icon,
  placeholder = comboboxPlaceholder,
  error,
  clearable = false,
  size,
  disabled,
  className,
  style,
  id: inputId,
  ...props
}: ComboboxFieldProps & { chips: boolean }): ReactNode {
  const combobox = useCombobox();
  const { controller, id, open, items, selected, multiple, draft } = combobox;
  const off = combobox.disabled || disabled === true;
  const text = comboboxText(items, selected, multiple, draft);

  const reset = () => {
    combobox.setDraft(null);
    combobox.setQuery("");
  };
  const clearSelection = () => {
    if (selected.length) combobox.setSelected([]);
  };

  const [behaviorRef] = useBehavior(comboboxFieldBehavior, {
    controller,
    open,
    disabled: off,
    multiple,
    selected: selected.length > 0,
    onOpenChange: combobox.setOpen,
    onInput: (next, composing) => {
      combobox.setDraft(next);
      if (!composing) combobox.setQuery(next);
    },
    onClose: reset,
    onClear: () => {
      clearSelection();
      reset();
    },
    onClearSelection: clearSelection,
    onRemove: (value) => combobox.setSelected(selected.filter((other) => other !== value)),
  });
  const [chipsRef] = useBehavior(comboboxChipsBehavior, undefined);

  const attrs = reactProps(
    comboboxFieldAttrs({
      variant,
      size: size ?? combobox.size,
      open,
      disabled: off,
      invalid: Boolean(error),
      multiple: chips,
      icon: Boolean(icon),
      chips: chips && selected.length > 0,
    }),
  );
  const inputAttrs = reactProps(comboboxInputAttrs({ id, open, invalid: Boolean(error), inputId }));
  const input = (
    <Input
      {...props}
      {...inputAttrs}
      // 多选时输入框按已输入的字数占宽,放不下才换行。
      {...(chips && { style: { inlineSize: `${text.length + 1}ch` } })}
      value={text}
      disabled={off}
      placeholder={chips && selected.length > 0 ? undefined : placeholder}
      autoComplete="off"
    />
  );

  return (
    <div {...attrs} className={cx(attrs.className, className)} style={style}>
      <div {...reactProps(comboboxControlAttrs())} ref={behaviorRef}>
        {Boolean(icon) && (
          <span data-part="icon" aria-hidden="true">
            {icon}
          </span>
        )}
        {chips ? (
          <div data-part="chips" ref={chipsRef}>
            {selected.map((value) => {
              const label = labelOf(items, value);
              return (
                <span key={value} {...reactProps(comboboxChipAttrs(value, label, items.find((item) => item.value === value)?.color))}>
                  <span data-part="chip-label">{label}</span>
                  <button {...reactProps(comboboxChipRemoveAttrs(label))} disabled={off}>
                    <Icon glyph={close} />
                  </button>
                </span>
              );
            })}
            {input}
          </div>
        ) : (
          input
        )}
        {clearable && (
          <button {...reactProps(comboboxClearAttrs(selected.length > 0 || text !== ""))} disabled={off}>
            <Icon glyph={close} />
          </button>
        )}
        <button {...reactProps(comboboxToggleAttrs())} disabled={off}>
          <Icon glyph={chevronDown} strokeWidth={2} />
        </button>
      </div>
      {(combobox.name !== undefined || combobox.required) && <ComboboxNative disabled={off} />}
      {error && <span {...reactProps(comboboxErrorAttrs(id))}>{error}</span>}
    </div>
  );
}

/** 参与原生表单与校验的隐藏控件。 */
function ComboboxNative({ disabled }: { disabled: boolean }): ReactNode {
  const { controller, selected, setSelected, setDraft, setQuery, initial, multiple, name, required } = useCombobox();
  const [ref] = useBehavior(menuFormBehavior, {
    focusTarget: () => controller.input,
    onReset: () => {
      setSelected(initial);
      setDraft(null);
      setQuery("");
    },
  });
  return (
    <select
      {...reactProps(menuNativeAttrs())}
      ref={ref}
      name={name}
      required={required}
      multiple={multiple}
      disabled={disabled}
      value={multiple ? selected : (selected[0] ?? "")}
      onChange={(event) =>
        setSelected(Array.from(event.target.selectedOptions, (option) => option.value).filter(Boolean))
      }
    >
      {!multiple && <option value="" />}
      {selected.map((value) => (
        <option key={value} value={value} />
      ))}
    </select>
  );
}

export interface ComboboxContentProps
  extends ComponentPropsWithRef<"div">,
    Pick<MenuPopupConfig, "side" | "align" | "sideOffset" | "collisionBoundary" | "collisionPadding"> {}

export function ComboboxContent({
  side,
  align,
  sideOffset,
  collisionBoundary,
  collisionPadding,
  children,
  ...props
}: ComboboxContentProps): ReactNode {
  const { controller, id, open, setOpen, size, multiple } = useCombobox();
  const behavior = useMemo(() => comboboxContentBehavior(controller), [controller]);
  return (
    <MenuPopup
      {...props}
      menu={controller.menu}
      id={id}
      open={open}
      onOpenChange={setOpen}
      size={size}
      popupAttrs={comboboxContentAttrs}
      behavior={behavior}
      config={{ side, align, sideOffset, collisionBoundary, collisionPadding, multiple }}
    >
      <ComboboxRowsProvider>{children}</ComboboxRowsProvider>
    </MenuPopup>
  );
}

function ComboboxRowsProvider({ children }: { children: ReactNode }): ReactNode {
  const combobox = useCombobox();
  const rows = useHeldWhileClosed(
    comboboxRows({
      items: combobox.items,
      selected: combobox.selected,
      multiple: combobox.multiple,
      query: combobox.query,
      filter: combobox.filter,
      hideSelected: combobox.hideSelected,
      creatable: combobox.onCreate !== undefined,
    }),
    combobox.open,
  );
  return <RowsContext value={rows}>{children}</RowsContext>;
}

export interface ComboboxListProps extends Omit<ComponentPropsWithRef<"div">, "children"> {
  renderItem?: (item: ComboboxItemData) => ReactNode;
}

function defaultItem(item: ComboboxItemData): ReactNode {
  return <ComboboxItem value={item.value} icon={item.icon} disabled={item.disabled ?? false} />;
}

export function ComboboxList({ renderItem = defaultItem, ...props }: ComboboxListProps): ReactNode {
  const { id, multiple } = useCombobox();
  const { rows, create } = useRows();
  return (
    <div {...props} {...reactProps(comboboxListAttrs(id, multiple))}>
      {rows.map((item) => (
        <Fragment key={item.value}>{renderItem(item)}</Fragment>
      ))}
      {create !== null && <ComboboxCreate key={CREATE} query={create} />}
    </div>
  );
}

function ComboboxCreate({ query }: { query: string }): ReactNode {
  const combobox = useCombobox();
  const itemId = useId();
  const label = combobox.createLabel(query);
  const [ref] = useBehavior(menuItemBehavior, {
    onSelect: () => {
      const item = combobox.onCreate?.(query);
      if (item && !combobox.selected.includes(item.value)) {
        combobox.setSelected(combobox.multiple ? [...combobox.selected, item.value] : [item.value]);
      }
      combobox.setOpen(false);
      combobox.setDraft(null);
      combobox.setQuery("");
    },
  });
  return (
    <div {...reactProps(menuOptionAttrs({ id: itemId, value: CREATE, label, keepOpen: true }))} ref={ref}>
      <span data-part="icon" aria-hidden="true">
        <Icon glyph={plus} />
      </span>
      <span data-part="text">{label}</span>
    </div>
  );
}

export interface ComboboxItemProps extends ComponentPropsWithRef<"div"> {
  value: string;
  icon?: ReactNode;
  disabled?: boolean;
}

export function ComboboxItem({ value, icon, disabled, children, ref, ...props }: ComboboxItemProps): ReactNode {
  const combobox = useCombobox();
  const itemId = useId();
  const label = labelOf(combobox.items, value);
  const [behaviorRef] = useBehavior(menuItemBehavior, {
    onSelect: () => {
      const next = comboboxPick(value, combobox.selected, combobox.multiple, combobox.query);
      combobox.setSelected(next.selected);
      if (!next.open) combobox.setOpen(false);
      if (next.reset) {
        combobox.setDraft(null);
        combobox.setQuery("");
      }
    },
  });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const selected = combobox.selected.includes(value);
  const attrs = reactProps(menuOptionAttrs({ id: itemId, value, label, disabled, selected, keepOpen: true }));
  return (
    <div {...props} {...attrs} ref={rootRef}>
      {Boolean(icon) && (
        <span data-part="icon" aria-hidden="true">
          {icon}
        </span>
      )}
      <span data-part="text">{children ?? label}</span>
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

export interface ComboboxEmptyProps extends ComponentPropsWithRef<"div"> {
  /** `hideSelected` 把列表移空时改显示它。 */
  allSelected?: ReactNode;
}

export function ComboboxEmpty({ children, allSelected, ...props }: ComboboxEmptyProps): ReactNode {
  const rows = useRows();
  return (
    <div {...props} {...reactProps(menuEmptyAttrs())}>
      {rows.empty ? (rows.allSelected && allSelected !== undefined ? allSelected : children) : null}
    </div>
  );
}
