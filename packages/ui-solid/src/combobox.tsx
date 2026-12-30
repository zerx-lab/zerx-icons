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
  menuItemBehavior,
  menuOptionAttrs,
} from "@zerx-ui/core/menu";
import {
  batch,
  children,
  createContext,
  createMemo,
  createSignal,
  createUniqueId,
  For,
  Show,
  splitProps,
  useContext,
  type Accessor,
  type JSX,
} from "solid-js";
import { createBehavior, createControllable, domAttrs, mergeRefs, SurfaceContext } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import { Input, type InputProps } from "./input.tsx";
import {
  createHeldWhileClosed,
  createMenuPopup,
  createMenuRoot,
  MenuContext,
  MenuNative,
  MenuPopup,
  type MenuContextValue,
  type MenuPopupExtraOptions,
} from "./menu.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/combobox.css";

export type { ComboboxSize, ComboboxVariant } from "@zerx-ui/core/combobox";

export type ComboboxItemData = ListItemData<JSX.Element>;

/** 新建行的值:私有区字符开头,不与使用者的值冲突。 */
const CREATE = "\uE000create";

interface ComboboxState {
  controller: ListController;
  root: MenuContextValue;
  items: Accessor<ComboboxItemData[]>;
  multiple: Accessor<boolean>;
  selected: Accessor<string[]>;
  setSelected: (selected: string[]) => void;
  initial: string[];
  /** 正在改的框内文字;`null` 显示选中项标签。 */
  draft: Accessor<string | null>;
  setDraft: (draft: string | null) => void;
  query: Accessor<string>;
  setQuery: (query: string) => void;
  /** 使用者的 `filter`、`onCreate` 等原样从这里读。 */
  props: ComboboxProps;
}

const ComboboxContext = createContext<ComboboxState>();
const RowsContext = createContext<Accessor<ComboboxRows<JSX.Element>>>();

function useCombobox(): ComboboxState {
  const context = useContext(ComboboxContext);
  if (!context) throw new Error("Combobox 的部件要放在 <Combobox> 里");
  return context;
}

function useRows(): Accessor<ComboboxRows<JSX.Element>> {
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
  children?: JSX.Element;
}

export function Combobox(props: ComboboxProps): JSX.Element {
  const controller = createListController();
  const root = createMenuRoot(controller.menu, props);
  const [raw, setRaw] = createControllable<string | string[]>(
    () => props.value,
    props.defaultValue ?? (props.multiple ? [] : ""),
    (next) => props.onValueChange?.(next),
  );
  const [draft, setDraft] = createSignal<string | null>(null);
  const [query, setQuery] = createSignal("");
  const multiple = () => props.multiple ?? false;
  const state: ComboboxState = {
    controller,
    root,
    items: createMemo(() => normalizeItems(props.items)),
    multiple,
    selected: createMemo(() => comboboxSelection(raw())),
    setSelected: (selected) => setRaw(multiple() ? selected : (selected[0] ?? "")),
    initial: comboboxSelection(props.defaultValue),
    draft,
    setDraft,
    query,
    setQuery,
    props,
  };
  return <ComboboxContext.Provider value={state}>{props.children}</ComboboxContext.Provider>;
}

type ComboboxFieldProps = Omit<
  JSX.InputHTMLAttributes<HTMLInputElement>,
  "value" | "size" | "type" | "children" | "style"
> & {
  variant?: ComboboxVariant;
  icon?: JSX.Element;
  error?: string | undefined;
  clearable?: boolean;
  size?: ComboboxSize;
  /** 落在外层字段上。 */
  style?: JSX.CSSProperties | string;
};

export type ComboboxInputProps = ComboboxFieldProps;
export type ComboboxChipsProps = ComboboxFieldProps;

export function ComboboxInput(props: ComboboxInputProps): JSX.Element {
  return <ComboboxField {...props} chips={false} />;
}

export function ComboboxChips(props: ComboboxChipsProps): JSX.Element {
  return <ComboboxField {...props} chips />;
}

function ComboboxField(props: ComboboxFieldProps & { chips: boolean }): JSX.Element {
  const combobox = useCombobox();
  const { controller, root, items, multiple, selected, draft } = combobox;
  const [local, rest] = splitProps(props, [
    "chips",
    "variant",
    "icon",
    "placeholder",
    "error",
    "clearable",
    "size",
    "disabled",
    "class",
    "style",
    "id",
  ]);
  const off = () => root.disabled() || local.disabled === true;
  const text = createMemo(() => comboboxText(items(), selected(), multiple(), draft()));

  const reset = () =>
    batch(() => {
      combobox.setDraft(null);
      combobox.setQuery("");
    });
  const clearSelection = () => {
    if (selected().length) combobox.setSelected([]);
  };

  const behavior = createBehavior(comboboxFieldBehavior, () => ({
    controller,
    open: root.open(),
    disabled: off(),
    multiple: multiple(),
    selected: selected().length > 0,
    onOpenChange: root.setOpen,
    onInput: (next: string, composing: boolean) =>
      batch(() => {
        combobox.setDraft(next);
        if (!composing) combobox.setQuery(next);
      }),
    onClose: reset,
    onClear: () =>
      batch(() => {
        clearSelection();
        reset();
      }),
    onClearSelection: clearSelection,
    onRemove: (value: string) => combobox.setSelected(selected().filter((other) => other !== value)),
  }));
  const chips = createBehavior(comboboxChipsBehavior, () => undefined);

  const icon = children(() => local.icon);
  const chipped = () => local.chips && selected().length > 0;
  const attrs = () =>
    comboboxFieldAttrs({
      variant: local.variant,
      size: local.size ?? root.size(),
      open: root.open(),
      disabled: off(),
      invalid: Boolean(local.error),
      multiple: local.chips,
      icon: Boolean(icon()),
      chips: chipped(),
    });
  const input = (
    <Input
      {...(rest as InputProps)}
      {...domAttrs(
        comboboxInputAttrs({ id: root.id, open: root.open(), invalid: Boolean(local.error), inputId: local.id }),
      )}
      // 多选时输入框按已输入的字数占宽,放不下才换行。
      style={local.chips ? { "inline-size": `${text().length + 1}ch` } : undefined}
      value={text()}
      disabled={off()}
      placeholder={chipped() ? undefined : (local.placeholder ?? comboboxPlaceholder)}
      autoComplete="off"
    />
  );

  return (
    <div {...domAttrs(attrs())} class={cx(attrs().class, local.class)} style={local.style}>
      <div {...domAttrs(comboboxControlAttrs())} ref={behavior.ref}>
        <Show when={icon()}>
          <span data-part="icon" aria-hidden="true">
            {icon()}
          </span>
        </Show>
        {local.chips ? (
          <div data-part="chips" ref={chips.ref}>
            <For each={selected()}>
              {(value) => {
                const label = () => labelOf(items(), value);
                return (
                  <span
                    {...domAttrs(
                      comboboxChipAttrs(value, label(), items().find((item) => item.value === value)?.color),
                    )}
                  >
                    <span data-part="chip-label">{label()}</span>
                    <button {...domAttrs(comboboxChipRemoveAttrs(label()))} disabled={off()}>
                      <Icon glyph={close} />
                    </button>
                  </span>
                );
              }}
            </For>
            {input}
          </div>
        ) : (
          input
        )}
        <Show when={local.clearable}>
          <button {...domAttrs(comboboxClearAttrs(selected().length > 0 || text() !== ""))} disabled={off()}>
            <Icon glyph={close} />
          </button>
        </Show>
        <button {...domAttrs(comboboxToggleAttrs())} disabled={off()}>
          <Icon glyph={chevronDown} strokeWidth={2} />
        </button>
      </div>
      <Show when={combobox.props.name !== undefined || combobox.props.required}>
        <MenuNative
          values={selected()}
          multiple={multiple()}
          name={combobox.props.name}
          required={combobox.props.required ?? false}
          disabled={off()}
          focusTarget={() => controller.input}
          onValuesChange={combobox.setSelected}
          onReset={() =>
            batch(() => {
              combobox.setSelected(combobox.initial);
              reset();
            })
          }
        />
      </Show>
      <Show when={local.error}>
        <span {...domAttrs(comboboxErrorAttrs(root.id))}>{local.error}</span>
      </Show>
    </div>
  );
}

export type ComboboxContentProps = JSX.HTMLAttributes<HTMLDivElement> &
  Pick<MenuPopupExtraOptions, "side" | "align" | "sideOffset" | "collisionBoundary" | "collisionPadding">;

export function ComboboxContent(props: ComboboxContentProps): JSX.Element {
  const { controller, root, multiple, selected } = useCombobox();
  const substrate = useContext(SurfaceContext);
  const [local, rest] = splitProps(props, [
    "side",
    "align",
    "sideOffset",
    "collisionBoundary",
    "collisionPadding",
    "children",
  ]);
  const popup = createMenuPopup(
    root,
    () => {
      selected();
      return {
        side: local.side,
        align: local.align,
        sideOffset: local.sideOffset,
        collisionBoundary: local.collisionBoundary,
        collisionPadding: local.collisionPadding,
        multiple: multiple(),
      };
    },
    comboboxContentBehavior(controller),
  );
  return (
    <MenuContext.Provider value={root}>
      <MenuPopup
        {...rest}
        popup={popup}
        multiple={multiple()}
        attrs={comboboxContentAttrs({ id: root.id, size: root.size(), substrate: substrate() })}
      >
        <ComboboxRowsProvider>{local.children}</ComboboxRowsProvider>
      </MenuPopup>
    </MenuContext.Provider>
  );
}

function ComboboxRowsProvider(props: { children?: JSX.Element }): JSX.Element {
  const combobox = useCombobox();
  const rows = createHeldWhileClosed(
    createMemo(() =>
      comboboxRows({
        items: combobox.items(),
        selected: combobox.selected(),
        multiple: combobox.multiple(),
        query: combobox.query(),
        filter: combobox.props.filter,
        hideSelected: combobox.props.hideSelected ?? false,
        creatable: combobox.props.onCreate !== undefined,
      }),
    ),
    combobox.root.open,
  );
  return <RowsContext.Provider value={rows}>{props.children}</RowsContext.Provider>;
}

export type ComboboxListProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "children"> & {
  renderItem?: (item: ComboboxItemData) => JSX.Element;
};

function defaultItem(item: ComboboxItemData): JSX.Element {
  return <ComboboxItem value={item.value} icon={item.icon} disabled={item.disabled ?? false} />;
}

export function ComboboxList(props: ComboboxListProps): JSX.Element {
  const { root, multiple } = useCombobox();
  const rows = useRows();
  const [local, rest] = splitProps(props, ["renderItem"]);
  return (
    <div {...rest} {...domAttrs(comboboxListAttrs(root.id, multiple()))}>
      <For each={rows().rows}>{(item) => (local.renderItem ?? defaultItem)(item)}</For>
      <Show when={rows().create}>{(query) => <ComboboxCreate query={query()} />}</Show>
    </div>
  );
}

function ComboboxCreate(props: { query: string }): JSX.Element {
  const combobox = useCombobox();
  const itemId = createUniqueId();
  const label = createMemo(() => (combobox.props.createLabel ?? createItemLabel)(props.query));
  const behavior = createBehavior(menuItemBehavior, () => ({
    onSelect: () =>
      batch(() => {
        const item = combobox.props.onCreate?.(props.query);
        const selected = combobox.selected();
        if (item && !selected.includes(item.value)) {
          combobox.setSelected(combobox.multiple() ? [...selected, item.value] : [item.value]);
        }
        combobox.root.setOpen(false);
        combobox.setDraft(null);
        combobox.setQuery("");
      }),
  }));
  return (
    <div
      {...domAttrs(menuOptionAttrs({ id: itemId, value: CREATE, label: label(), keepOpen: true }))}
      ref={behavior.ref}
    >
      <span data-part="icon" aria-hidden="true">
        <Icon glyph={plus} />
      </span>
      <span data-part="text">{label()}</span>
    </div>
  );
}

export type ComboboxItemProps = JSX.HTMLAttributes<HTMLDivElement> & {
  value: string;
  icon?: JSX.Element;
  disabled?: boolean;
};

export function ComboboxItem(props: ComboboxItemProps): JSX.Element {
  const combobox = useCombobox();
  const itemId = createUniqueId();
  const [local, rest] = splitProps(props, ["value", "icon", "disabled", "children", "ref"]);
  const label = createMemo(() => labelOf(combobox.items(), local.value));
  const behavior = createBehavior(menuItemBehavior, () => ({
    onSelect: () =>
      batch(() => {
        const next = comboboxPick(local.value, combobox.selected(), combobox.multiple(), combobox.query());
        combobox.setSelected(next.selected);
        if (!next.open) combobox.root.setOpen(false);
        if (next.reset) {
          combobox.setDraft(null);
          combobox.setQuery("");
        }
      }),
  }));
  const icon = children(() => local.icon);
  const content = children(() => local.children);
  return (
    <div
      {...rest}
      {...domAttrs(
        menuOptionAttrs({
          id: itemId,
          value: local.value,
          label: label(),
          disabled: local.disabled,
          selected: combobox.selected().includes(local.value),
          keepOpen: true,
        }),
      )}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <Show when={icon()}>
        <span data-part="icon" aria-hidden="true">
          {icon()}
        </span>
      </Show>
      <span data-part="text">{content() ?? label()}</span>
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

export type ComboboxEmptyProps = JSX.HTMLAttributes<HTMLDivElement> & {
  /** `hideSelected` 把列表移空时改显示它。 */
  allSelected?: JSX.Element;
};

export function ComboboxEmpty(props: ComboboxEmptyProps): JSX.Element {
  const rows = useRows();
  const [local, rest] = splitProps(props, ["children", "allSelected"]);
  const allSelected = children(() => local.allSelected);
  return (
    <div {...rest} {...domAttrs(menuEmptyAttrs())}>
      <Show when={rows().empty}>
        {rows().allSelected && allSelected() !== undefined ? allSelected() : local.children}
      </Show>
    </div>
  );
}
