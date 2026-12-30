import { cx } from "@zerx-ui/core/attrs";
import {
  autocompleteClearAttrs,
  autocompleteCompletion,
  autocompleteContentAttrs,
  autocompleteControlAttrs,
  autocompleteFieldAttrs,
  autocompleteFieldBehavior,
  autocompleteGhostAttrs,
  autocompleteInputAttrs,
  autocompleteMatch,
  autocompletePopup,
  autocompleteRows,
  autocompleteStatusAttrs,
  createAutocompleteController,
  type AutocompletePopup,
  type AutocompleteRows,
  type AutocompleteSize,
} from "@zerx-ui/core/autocomplete";
import {
  comboboxContentBehavior,
  comboboxListAttrs,
  comboboxPlaceholder,
  normalizeItems,
  type ListController,
  type ListItemData,
} from "@zerx-ui/core/combobox";
import { arrowDown, close, cornerDownLeft, spinner } from "@zerx-ui/core/glyphs";
import { menuEmptyAttrs, menuItemBehavior, menuOptionAttrs } from "@zerx-ui/core/menu";
import {
  batch,
  children,
  createContext,
  createMemo,
  createSignal,
  createUniqueId,
  For,
  onCleanup,
  Show,
  splitProps,
  useContext,
  type Accessor,
  type JSX,
} from "solid-js";
import { createBehavior, createControllable, domAttrs, mergeRefs, SurfaceContext } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import { Input, type InputProps } from "./input.tsx";
import { Kbd } from "./kbd.tsx";
import {
  createHeldWhileClosed,
  createMenuPopup,
  createMenuRoot,
  MenuContext,
  MenuPopup,
  type MenuContextValue,
  type MenuPopupExtraOptions,
} from "./menu.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/autocomplete.css";

export type { AutocompleteSize } from "@zerx-ui/core/autocomplete";

export type AutocompleteItemData = ListItemData<JSX.Element>;

interface AutocompleteState {
  controller: ListController;
  root: MenuContextValue;
  /** 弹层实际渲染着。 */
  shown: Accessor<boolean>;
  /** `AutocompleteEmpty` 显示内容。 */
  empty: Accessor<boolean>;
  loading: Accessor<boolean>;
  items: Accessor<AutocompleteItemData[]>;
  value: Accessor<string>;
  setValue: (value: string) => void;
  /** 框里显示的文字(输入法组合中的文字也算)。 */
  text: Accessor<string>;
  setDraft: (draft: string | null) => void;
  completion: Accessor<string | null>;
  rows: Accessor<AutocompleteRows<JSX.Element>>;
}

const AutocompleteContext = createContext<AutocompleteState>();

function useAutocomplete(): AutocompleteState {
  const context = useContext(AutocompleteContext);
  if (!context) throw new Error("Autocomplete 的部件要放在 <Autocomplete> 里");
  return context;
}

export interface AutocompleteProps {
  items: readonly (string | AutocompleteItemData)[];
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  /** `null` 原样显示 `items`。 */
  filter?: ((item: AutocompleteItemData, query: string) => boolean) | null;
  limit?: number;
  inlineComplete?: boolean;
  loading?: boolean;
  disabled?: boolean;
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  size?: AutocompleteSize;
  children?: JSX.Element;
}

export function Autocomplete(props: AutocompleteProps): JSX.Element {
  const controller = createAutocompleteController();
  const root = createMenuRoot(controller.menu, props);
  const [value, setValue] = createControllable(
    () => props.value,
    props.defaultValue ?? "",
    (next) => props.onValueChange?.(next),
  );
  const [draft, setDraft] = createSignal<string | null>(null);
  const items = createMemo(() => normalizeItems(props.items));
  const [highlight, setHighlight] = createSignal(controller.snapshot);
  onCleanup(controller.subscribe(() => setHighlight(controller.snapshot)));
  const rows = createMemo(() =>
    autocompleteRows({ items: items(), query: value(), filter: props.filter, limit: props.limit }),
  );
  const loading = () => props.loading ?? false;

  // 弹层在不在要看上一次的结果:加载中不打开空框,已经打开的保持不动。
  const popup = createMemo<AutocompletePopup>(
    (previous) =>
      autocompletePopup({
        open: root.open() && !root.disabled(),
        query: value(),
        rows: rows().rows.length,
        loading: loading(),
        wasShown: previous.shown,
        wasEmpty: previous.wasEmpty,
      }),
    { shown: false, empty: false, wasEmpty: false },
  );
  const shown = createMemo(() => popup().shown);
  const text = () => draft() ?? value();
  const completion = createMemo(() =>
    (props.inlineComplete ?? true) && shown() && draft() === null
      ? autocompleteCompletion(text(), rows().rows, highlight())
      : null,
  );

  const state: AutocompleteState = {
    controller,
    root,
    shown,
    empty: () => popup().empty,
    loading,
    items,
    value,
    setValue,
    text,
    setDraft,
    completion,
    rows,
  };
  return <AutocompleteContext.Provider value={state}>{props.children}</AutocompleteContext.Provider>;
}

export type AutocompleteInputProps = Omit<
  JSX.InputHTMLAttributes<HTMLInputElement>,
  "value" | "size" | "type" | "children" | "style"
> & {
  icon?: JSX.Element;
  error?: boolean;
  clearable?: boolean;
  /** 落在外层字段上。 */
  style?: JSX.CSSProperties | string;
};

export function AutocompleteInput(props: AutocompleteInputProps): JSX.Element {
  const autocomplete = useAutocomplete();
  const { controller, root, shown, loading, text, completion, setValue, setDraft } = autocomplete;
  const [local, rest] = splitProps(props, [
    "icon",
    "placeholder",
    "error",
    "clearable",
    "disabled",
    "class",
    "style",
    "id",
  ]);
  const off = () => root.disabled() || local.disabled === true;
  const behavior = createBehavior(autocompleteFieldBehavior, () => {
    // 文字变了行为要重新量尾部提示。
    text();
    return {
      controller,
      open: root.open(),
      shown: shown(),
      disabled: off(),
      loading: loading(),
      completion: completion(),
      onOpenChange: root.setOpen,
      onInput: (next: string, composing: boolean) =>
        batch(() => {
          setDraft(composing ? next : null);
          if (!composing) setValue(next);
        }),
      onPick: (label: string) =>
        batch(() => {
          setDraft(null);
          setValue(label);
          root.setOpen(false);
        }),
      onClear: () =>
        batch(() => {
          setDraft(null);
          setValue("");
        }),
    };
  });

  const icon = children(() => local.icon);
  const attrs = () =>
    autocompleteFieldAttrs({
      size: root.size(),
      open: shown(),
      disabled: off(),
      invalid: local.error ?? false,
      loading: loading(),
    });
  const spin = () => (
    <span data-part="spinner" aria-hidden="true">
      <Icon glyph={spinner} />
    </span>
  );

  return (
    <div {...domAttrs(attrs())} class={cx(attrs().class, local.class)} style={local.style}>
      <div {...domAttrs(autocompleteControlAttrs())} ref={behavior.ref}>
        <Show when={icon()}>
          <span data-part="leading">
            <span data-part="icon" aria-hidden="true">
              {icon()}
            </span>
            {spin()}
          </span>
        </Show>
        <span data-part="area">
          <Input
            {...(rest as InputProps)}
            {...domAttrs(
              autocompleteInputAttrs({
                id: root.id,
                open: shown(),
                invalid: local.error ?? false,
                loading: loading(),
                inputId: local.id,
              }),
            )}
            value={text()}
            disabled={off()}
            placeholder={local.placeholder ?? comboboxPlaceholder}
            autoComplete="off"
          />
          <Show when={completion()}>
            {(full) => (
              <span {...domAttrs(autocompleteGhostAttrs())}>
                <span data-part="ghost-typed">{text()}</span>
                <span data-part="ghost-rest">{full().slice(text().length)}</span>
                <Kbd>Tab</Kbd>
              </span>
            )}
          </Show>
        </span>
        <span data-part="hint" aria-hidden="true">
          <Icon glyph={arrowDown} />
        </span>
        <Show when={!icon()}>{spin()}</Show>
        <Show when={local.clearable}>
          <button {...domAttrs(autocompleteClearAttrs(text() !== ""))} disabled={off()}>
            <Icon glyph={close} />
          </button>
        </Show>
      </div>
    </div>
  );
}

export type AutocompleteContentProps = JSX.HTMLAttributes<HTMLDivElement> &
  Pick<
    MenuPopupExtraOptions,
    "side" | "align" | "sideOffset" | "collisionBoundary" | "collisionPadding" | "avoidCollisions"
  >;

export function AutocompleteContent(props: AutocompleteContentProps): JSX.Element {
  const { controller, root, shown, rows } = useAutocomplete();
  const substrate = useContext(SurfaceContext);
  const [local, rest] = splitProps(props, [
    "side",
    "align",
    "sideOffset",
    "collisionBoundary",
    "collisionPadding",
    "avoidCollisions",
  ]);
  // 弹层跟着 `shown` 走:打开了但没有可显示的内容时不渲染。
  const context: MenuContextValue = { ...root, open: shown };
  const popup = createMenuPopup(
    context,
    () => {
      rows();
      return {
        side: local.side,
        align: local.align,
        sideOffset: local.sideOffset,
        collisionBoundary: local.collisionBoundary,
        collisionPadding: local.collisionPadding,
        avoidCollisions: local.avoidCollisions,
      };
    },
    comboboxContentBehavior(controller),
  );
  return (
    <MenuContext.Provider value={context}>
      <MenuPopup
        {...rest}
        popup={popup}
        attrs={autocompleteContentAttrs({ id: root.id, size: root.size(), substrate: substrate() })}
      />
    </MenuContext.Provider>
  );
}

export type AutocompleteListProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "children"> & {
  renderItem?: (item: AutocompleteItemData) => JSX.Element;
};

function defaultItem(item: AutocompleteItemData): JSX.Element {
  return <AutocompleteItem value={item.value} icon={item.icon} disabled={item.disabled ?? false} />;
}

export function AutocompleteList(props: AutocompleteListProps): JSX.Element {
  const { root, shown, rows } = useAutocomplete();
  const [local, rest] = splitProps(props, ["renderItem"]);
  const held = createHeldWhileClosed(() => rows().rows, shown);
  return (
    <div {...rest} {...domAttrs(comboboxListAttrs(root.id))}>
      <For each={held()}>{(item) => (local.renderItem ?? defaultItem)(item)}</For>
    </div>
  );
}

export type AutocompleteItemProps = JSX.HTMLAttributes<HTMLDivElement> & {
  value: string;
  icon?: JSX.Element;
  disabled?: boolean;
};

export function AutocompleteItem(props: AutocompleteItemProps): JSX.Element {
  const autocomplete = useAutocomplete();
  const itemId = createUniqueId();
  const [local, rest] = splitProps(props, ["value", "icon", "disabled", "children", "ref"]);
  const label = createMemo(
    () => autocomplete.items().find((item) => item.value === local.value)?.label ?? local.value,
  );
  const behavior = createBehavior(menuItemBehavior, () => ({
    onSelect: () =>
      batch(() => {
        const picked = label();
        autocomplete.setDraft(null);
        autocomplete.setValue(picked);
        autocomplete.root.setOpen(false);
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
      <span data-part="text">{content() ?? <AutocompleteMatch text={label()} query={autocomplete.value()} />}</span>
      <span data-part="enter" aria-hidden="true">
        <Icon glyph={cornerDownLeft} />
      </span>
    </div>
  );
}

export type AutocompleteEmptyProps = JSX.HTMLAttributes<HTMLDivElement>;

export function AutocompleteEmpty(props: AutocompleteEmptyProps): JSX.Element {
  const { empty, shown } = useAutocomplete();
  const [local, rest] = splitProps(props, ["children"]);
  const held = createHeldWhileClosed(empty, shown);
  return (
    <div {...rest} {...domAttrs(menuEmptyAttrs())}>
      <Show when={held()}>{local.children}</Show>
    </div>
  );
}

export type AutocompleteStatusProps = JSX.HTMLAttributes<HTMLDivElement> & {
  /** 加载中显示,前面带小转圈。 */
  loadingLabel?: JSX.Element;
  moreLabel?: (hiddenCount: number) => string;
};

export function AutocompleteStatus(props: AutocompleteStatusProps): JSX.Element {
  const { loading, rows, shown } = useAutocomplete();
  const [local, rest] = splitProps(props, ["loadingLabel", "moreLabel", "children"]);
  const hidden = createHeldWhileClosed(() => rows().hidden, shown);
  const content = children(() => local.children);
  const loadingLabel = children(() => local.loadingLabel);
  const fallback = (): JSX.Element => {
    if (loading() && loadingLabel()) {
      return (
        <>
          <span data-part="spinner">
            <Icon glyph={spinner} />
          </span>
          {loadingLabel()}
        </>
      );
    }
    if (hidden() === 0) return null;
    return local.moreLabel?.(hidden()) ?? `${hidden()} more`;
  };
  return (
    <div {...rest} {...domAttrs(autocompleteStatusAttrs())}>
      {content() ?? fallback()}
    </div>
  );
}

export interface AutocompleteMatchProps {
  text: string;
  query: string;
}

export function AutocompleteMatch(props: AutocompleteMatchProps): JSX.Element {
  const parts = createMemo(() => autocompleteMatch(props.text, props.query));
  return (
    <Show when={parts()[1]} fallback={props.text}>
      {parts()[0]}
      <span data-part="match">{parts()[1]}</span>
      {parts()[2]}
    </Show>
  );
}
