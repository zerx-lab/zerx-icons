import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/autocomplete.css";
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
  createContext,
  Fragment,
  useContext,
  useId,
  useMemo,
  useState,
  useSyncExternalStore,
  type ComponentPropsWithRef,
  type InputHTMLAttributes,
  type ReactNode,
  type Ref,
} from "react";
import { reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import { Input } from "./input.tsx";
import { Kbd } from "./kbd.tsx";
import { MenuPopup, useCreateMenuRoot, useHeldWhileClosed, type MenuPopupConfig } from "./menu.tsx";

export type { AutocompleteSize } from "@zerx-ui/core/autocomplete";

export type AutocompleteItemData = ListItemData<ReactNode>;

interface AutocompleteState {
  controller: ListController;
  id: string;
  open: boolean;
  setOpen: (open: boolean) => void;
  /** 弹层实际渲染着。 */
  shown: boolean;
  /** `AutocompleteEmpty` 显示内容。 */
  empty: boolean;
  size: AutocompleteSize | undefined;
  disabled: boolean;
  loading: boolean;
  items: AutocompleteItemData[];
  value: string;
  setValue: (value: string) => void;
  /** 框里显示的文字(输入法组合中的文字也算)。 */
  text: string;
  setDraft: (draft: string | null) => void;
  completion: string | null;
  rows: AutocompleteRows<ReactNode>;
}

const AutocompleteContext = createContext<AutocompleteState | null>(null);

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
  children?: ReactNode;
}

export function Autocomplete({
  items,
  value,
  defaultValue = "",
  onValueChange,
  filter,
  limit,
  inlineComplete = true,
  loading = false,
  children,
  ...options
}: AutocompleteProps): ReactNode {
  const root = useCreateMenuRoot(options);
  const [controller] = useState(createAutocompleteController);
  const [current, setValue] = useControllable(value, defaultValue, onValueChange);
  const [draft, setDraft] = useState<string | null>(null);
  const data = useMemo(() => normalizeItems(items), [items]);
  const highlight = useSyncExternalStore(
    controller.subscribe,
    () => controller.snapshot,
    () => controller.snapshot,
  );
  const rows = autocompleteRows({ items: data, query: current, filter, limit });

  // 弹层在不在要看上一次的结果:加载中不打开空框,已经打开的保持不动。
  const [memory, setMemory] = useState({ shown: false, wasEmpty: false });
  const popup = autocompletePopup({
    open: root.open && !root.disabled,
    query: current,
    rows: rows.rows.length,
    loading,
    wasShown: memory.shown,
    wasEmpty: memory.wasEmpty,
  });
  if (popup.shown !== memory.shown || popup.wasEmpty !== memory.wasEmpty) {
    setMemory({ shown: popup.shown, wasEmpty: popup.wasEmpty });
  }

  const text = draft ?? current;
  const completion =
    inlineComplete && popup.shown && draft === null ? autocompleteCompletion(text, rows.rows, highlight) : null;

  const state: AutocompleteState = {
    controller,
    id: root.id,
    open: root.open,
    setOpen: root.setOpen,
    shown: popup.shown,
    empty: popup.empty,
    size: root.size,
    disabled: root.disabled,
    loading,
    items: data,
    value: current,
    setValue,
    text,
    setDraft,
    completion,
    rows,
  };
  return <AutocompleteContext value={state}>{children}</AutocompleteContext>;
}

export interface AutocompleteInputProps
  extends Omit<InputHTMLAttributes<HTMLInputElement>, "value" | "defaultValue" | "size" | "type" | "children"> {
  icon?: ReactNode;
  error?: boolean;
  clearable?: boolean;
  ref?: Ref<HTMLInputElement>;
}

export function AutocompleteInput({
  icon,
  placeholder = comboboxPlaceholder,
  error = false,
  clearable = false,
  disabled,
  className,
  style,
  id: inputId,
  ...props
}: AutocompleteInputProps): ReactNode {
  const autocomplete = useAutocomplete();
  const { controller, id, open, shown, loading, text, completion, setValue, setDraft, setOpen } = autocomplete;
  const off = autocomplete.disabled || disabled === true;
  const [behaviorRef] = useBehavior(autocompleteFieldBehavior, {
    controller,
    open,
    shown,
    disabled: off,
    loading,
    completion,
    onOpenChange: setOpen,
    onInput: (next, composing) => {
      setDraft(composing ? next : null);
      if (!composing) setValue(next);
    },
    onPick: (label) => {
      setDraft(null);
      setValue(label);
      setOpen(false);
    },
    onClear: () => {
      setDraft(null);
      setValue("");
    },
  });

  const attrs = reactProps(
    autocompleteFieldAttrs({ size: autocomplete.size, open: shown, disabled: off, invalid: error, loading }),
  );
  const spin = (
    <span data-part="spinner" aria-hidden="true">
      <Icon glyph={spinner} />
    </span>
  );

  return (
    <div {...attrs} className={cx(attrs.className, className)} style={style}>
      <div {...reactProps(autocompleteControlAttrs())} ref={behaviorRef}>
        {Boolean(icon) && (
          <span data-part="leading">
            <span data-part="icon" aria-hidden="true">
              {icon}
            </span>
            {spin}
          </span>
        )}
        <span data-part="area">
          <Input
            {...props}
            {...reactProps(autocompleteInputAttrs({ id, open: shown, invalid: error, loading, inputId }))}
            value={text}
            disabled={off}
            placeholder={placeholder}
            autoComplete="off"
          />
          {completion !== null && (
            <span {...reactProps(autocompleteGhostAttrs())}>
              <span data-part="ghost-typed">{text}</span>
              <span data-part="ghost-rest">{completion.slice(text.length)}</span>
              <Kbd>Tab</Kbd>
            </span>
          )}
        </span>
        <span data-part="hint" aria-hidden="true">
          <Icon glyph={arrowDown} />
        </span>
        {!icon && spin}
        {clearable && (
          <button {...reactProps(autocompleteClearAttrs(text !== ""))} disabled={off}>
            <Icon glyph={close} />
          </button>
        )}
      </div>
    </div>
  );
}

export interface AutocompleteContentProps
  extends ComponentPropsWithRef<"div">,
    Pick<
      MenuPopupConfig,
      "side" | "align" | "sideOffset" | "collisionBoundary" | "collisionPadding" | "avoidCollisions"
    > {}

export function AutocompleteContent({
  side,
  align,
  sideOffset,
  collisionBoundary,
  collisionPadding,
  avoidCollisions,
  ...props
}: AutocompleteContentProps): ReactNode {
  const { controller, id, shown, setOpen, size } = useAutocomplete();
  const behavior = useMemo(() => comboboxContentBehavior(controller), [controller]);
  return (
    <MenuPopup
      {...props}
      menu={controller.menu}
      id={id}
      open={shown}
      onOpenChange={setOpen}
      size={size}
      popupAttrs={autocompleteContentAttrs}
      behavior={behavior}
      config={{ side, align, sideOffset, collisionBoundary, collisionPadding, avoidCollisions }}
    />
  );
}

export interface AutocompleteListProps extends Omit<ComponentPropsWithRef<"div">, "children"> {
  renderItem?: (item: AutocompleteItemData) => ReactNode;
}

function defaultItem(item: AutocompleteItemData): ReactNode {
  return <AutocompleteItem value={item.value} icon={item.icon} disabled={item.disabled ?? false} />;
}

export function AutocompleteList({ renderItem = defaultItem, ...props }: AutocompleteListProps): ReactNode {
  const { id, shown, rows } = useAutocomplete();
  const held = useHeldWhileClosed(rows.rows, shown);
  return (
    <div {...props} {...reactProps(comboboxListAttrs(id))}>
      {held.map((item) => (
        <Fragment key={item.value}>{renderItem(item)}</Fragment>
      ))}
    </div>
  );
}

export interface AutocompleteItemProps extends ComponentPropsWithRef<"div"> {
  value: string;
  icon?: ReactNode;
  disabled?: boolean;
}

export function AutocompleteItem({ value, icon, disabled, children, ref, ...props }: AutocompleteItemProps): ReactNode {
  const autocomplete = useAutocomplete();
  const itemId = useId();
  const label = autocomplete.items.find((item) => item.value === value)?.label ?? value;
  const [behaviorRef] = useBehavior(menuItemBehavior, {
    onSelect: () => {
      autocomplete.setDraft(null);
      autocomplete.setValue(label);
      autocomplete.setOpen(false);
    },
  });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(menuOptionAttrs({ id: itemId, value, label, disabled, keepOpen: true }));
  return (
    <div {...props} {...attrs} ref={rootRef}>
      {Boolean(icon) && (
        <span data-part="icon" aria-hidden="true">
          {icon}
        </span>
      )}
      <span data-part="text">{children ?? <AutocompleteMatch text={label} query={autocomplete.value} />}</span>
      <span data-part="enter" aria-hidden="true">
        <Icon glyph={cornerDownLeft} />
      </span>
    </div>
  );
}

export type AutocompleteEmptyProps = ComponentPropsWithRef<"div">;

export function AutocompleteEmpty({ children, ...props }: AutocompleteEmptyProps): ReactNode {
  const { empty, shown } = useAutocomplete();
  const held = useHeldWhileClosed(empty, shown);
  return (
    <div {...props} {...reactProps(menuEmptyAttrs())}>
      {held ? children : null}
    </div>
  );
}

export interface AutocompleteStatusProps extends ComponentPropsWithRef<"div"> {
  /** 加载中显示,前面带小转圈。 */
  loadingLabel?: ReactNode;
  moreLabel?: (hiddenCount: number) => string;
}

function defaultMoreLabel(hiddenCount: number): string {
  return `${hiddenCount} more`;
}

export function AutocompleteStatus({
  loadingLabel,
  moreLabel = defaultMoreLabel,
  children,
  ...props
}: AutocompleteStatusProps): ReactNode {
  const { loading, rows, shown } = useAutocomplete();
  const hidden = useHeldWhileClosed(rows.hidden, shown);
  let content: ReactNode = children ?? null;
  if (content === null && loading && Boolean(loadingLabel)) {
    content = (
      <>
        <span data-part="spinner">
          <Icon glyph={spinner} />
        </span>
        {loadingLabel}
      </>
    );
  } else if (content === null && hidden > 0) content = moreLabel(hidden);
  return (
    <div {...props} {...reactProps(autocompleteStatusAttrs())}>
      {content}
    </div>
  );
}

export interface AutocompleteMatchProps {
  text: string;
  query: string;
}

export function AutocompleteMatch({ text, query }: AutocompleteMatchProps): ReactNode {
  const [before, match, after] = autocompleteMatch(text, query);
  if (!match) return text;
  return (
    <>
      {before}
      <span data-part="match">{match}</span>
      {after}
    </>
  );
}
