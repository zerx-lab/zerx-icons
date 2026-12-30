import { cx } from "@zerx-ui/core/attrs";
import {
  COMMAND_MENU_DIALOG,
  commandMenuAttrs,
  commandMenuBehavior,
  commandMenuEmptyAttrs,
  commandMenuGroupAttrs,
  commandMenuHeadingAttrs,
  commandMenuHints,
  commandMenuInputAttrs,
  commandMenuInputRowAttrs,
  commandMenuItemAttrs,
  commandMenuListAttrs,
  commandMenuPlaceholder,
  commandMenuSections,
  commandMenuShortcutBehavior,
  type CommandMenuHint,
  type CommandMenuItemData as ItemData,
  type CommandMenuSection,
  type CommandMenuSize,
} from "@zerx-ui/core/command-menu";
import { DIALOG_SR_ONLY } from "@zerx-ui/core/dialog";
import { search } from "@zerx-ui/core/glyphs";
import { menuItemBehavior } from "@zerx-ui/core/menu";
import {
  batch,
  children,
  createContext,
  createMemo,
  createSignal,
  createUniqueId,
  For,
  onCleanup,
  onMount,
  Show,
  splitProps,
  useContext,
  type Accessor,
  type JSX,
} from "solid-js";
import {
  callHandler,
  createBehavior,
  createControllable,
  createTextValue,
  domAttrs,
  mergeRefs,
  PortalContext,
} from "./adapter.ts";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "./dialog.tsx";
import { Icon } from "./icon.tsx";
import { KbdGroup } from "./kbd.tsx";
import { Tabs, TabsItem, TabsList } from "./tabs.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/command-menu.css";

export type { CommandMenuHint, CommandMenuSize } from "@zerx-ui/core/command-menu";
export { ShortcutPlatform as CommandMenuPlatform } from "./kbd.tsx";

export type CommandMenuItemData = ItemData<JSX.Element>;

interface CommandMenuState {
  id: string;
  items: Accessor<readonly CommandMenuItemData[]>;
  sections: Accessor<CommandMenuSection<CommandMenuItemData>[]>;
  /** 框里显示的文字。 */
  text: Accessor<string>;
  /** 高亮行的 `value`。 */
  active: Accessor<string | null>;
  /** 有页签行。 */
  tabs: Accessor<boolean>;
  setTabs: (tabs: boolean) => void;
  /** 在对话框里。 */
  inDialog: boolean;
  pick: (value: string) => void;
}

const CommandMenuContext = createContext<CommandMenuState>();

/** 在 `CommandMenuDialog` 里时是它的关闭函数。 */
const CommandDialogContext = createContext<() => void>();

function useCommandMenu(): CommandMenuState {
  const context = useContext(CommandMenuContext);
  if (!context) throw new Error("CommandMenu 的部件要放在 <CommandMenu> 里");
  return context;
}

export type CommandMenuProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "onSelect"> & {
  items: readonly CommandMenuItemData[];
  onSelect?: (item: CommandMenuItemData) => void;
  filter?: (item: CommandMenuItemData, query: string) => boolean;
  query?: string;
  defaultQuery?: string;
  onQueryChange?: (query: string) => void;
  suggestions?: readonly string[];
  suggestionsLabel?: string;
  closeOnSelect?: boolean;
  size?: CommandMenuSize;
};

export function CommandMenu(props: CommandMenuProps): JSX.Element {
  const id = createUniqueId();
  const close = useContext(CommandDialogContext);
  const [local, rest] = splitProps(props, [
    "items",
    "onSelect",
    "filter",
    "query",
    "defaultQuery",
    "onQueryChange",
    "suggestions",
    "suggestionsLabel",
    "closeOnSelect",
    "size",
    "class",
    "ref",
  ]);
  const [query, setQuery] = createControllable(
    () => local.query,
    local.defaultQuery ?? "",
    (next) => local.onQueryChange?.(next),
  );
  const [draft, setDraft] = createSignal<string | null>(null);
  const [active, setActive] = createSignal<string | null>(null);
  const [tabs, setTabs] = createSignal(false);
  const behavior = createBehavior(commandMenuBehavior, () => ({
    inDialog: close !== undefined,
    onInput: (next: string, composing: boolean) =>
      batch(() => {
        setDraft(composing ? next : null);
        if (!composing) setQuery(next);
      }),
    onActiveChange: setActive,
  }));
  const state: CommandMenuState = {
    id,
    items: () => local.items,
    sections: createMemo(() =>
      commandMenuSections({
        items: local.items,
        query: query(),
        filter: local.filter,
        suggestions: local.suggestions,
        suggestionsLabel: local.suggestionsLabel,
      }),
    ),
    text: () => draft() ?? query(),
    active,
    tabs,
    setTabs,
    inDialog: close !== undefined,
    pick: (value) => {
      const item = local.items.find((other) => other.value === value);
      if (item) local.onSelect?.(item);
      if (local.closeOnSelect ?? true) close?.();
    },
  };
  return (
    <CommandMenuContext.Provider value={state}>
      <div
        {...rest}
        {...domAttrs(commandMenuAttrs({ size: local.size }))}
        class={cx(commandMenuAttrs({ size: local.size }).class, local.class)}
        ref={mergeRefs(behavior.ref, local.ref)}
      />
    </CommandMenuContext.Provider>
  );
}

export type CommandMenuInputProps = Omit<
  JSX.InputHTMLAttributes<HTMLInputElement>,
  "value" | "size" | "type" | "children"
> & {
  /** `null` 不显示图标。 */
  icon?: JSX.Element;
};

export function CommandMenuInput(props: CommandMenuInputProps): JSX.Element {
  const menu = useCommandMenu();
  const [local, rest] = splitProps(props, ["placeholder", "icon", "onInput", "ref"]);
  const icon = children(() => local.icon);
  // 文字由行为上报;这里只负责写回框里,父级没接受新值时也退回去。
  const text = createTextValue(menu.text, undefined, () => {});
  return (
    <div {...domAttrs(commandMenuInputRowAttrs())}>
      <Show when={icon() !== null}>
        <span data-part="icon" aria-hidden="true">
          {icon() ?? <Icon glyph={search} />}
        </span>
      </Show>
      <input
        autocomplete="off"
        autocorrect="off"
        autocapitalize="off"
        spellcheck={false}
        {...rest}
        {...domAttrs(commandMenuInputAttrs({ id: menu.id, autoFocus: menu.inDialog }))}
        type="text"
        placeholder={local.placeholder ?? commandMenuPlaceholder}
        value={text.initial}
        onInput={(event) => {
          callHandler(local.onInput, event);
          text.input(event.currentTarget.value);
        }}
        ref={mergeRefs(text.ref, local.ref)}
      />
    </div>
  );
}

export interface CommandMenuTab {
  value: string;
  label: string;
  icon?: JSX.Element;
}

export interface CommandMenuTabsProps {
  tabs: readonly CommandMenuTab[];
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  children?: JSX.Element;
}

export function CommandMenuTabs(props: CommandMenuTabsProps): JSX.Element {
  const { setTabs } = useCommandMenu();
  // 页脚的 `Tabs ← →` 提示看它在不在。
  onMount(() => setTabs(true));
  onCleanup(() => setTabs(false));
  return (
    <div data-part="tabs" data-zx-size="compact">
      <Tabs
        value={props.value}
        defaultValue={props.defaultValue ?? props.tabs[0]?.value}
        onValueChange={props.onValueChange}
        size="compact"
      >
        <TabsList ariaLabel="Command categories">
          <For each={props.tabs}>{(tab) => <TabsItem value={tab.value} label={tab.label} icon={tab.icon} />}</For>
        </TabsList>
      </Tabs>
      {props.children}
    </div>
  );
}

export type CommandMenuFiltersProps = JSX.HTMLAttributes<HTMLDivElement>;

export function CommandMenuFilters(props: CommandMenuFiltersProps): JSX.Element {
  return <div {...props} data-part="filters" data-zx-size="compact" />;
}

export type CommandMenuListProps = JSX.HTMLAttributes<HTMLDivElement> & {
  renderItem?: (item: CommandMenuItemData) => JSX.Element;
};

function defaultItem(item: CommandMenuItemData): JSX.Element {
  return (
    <CommandMenuItem
      value={item.value}
      label={item.label}
      description={item.description}
      icon={item.icon}
      shortcut={item.shortcut}
      disabled={item.disabled}
      destructive={item.destructive}
    />
  );
}

export function CommandMenuList(props: CommandMenuListProps): JSX.Element {
  const menu = useCommandMenu();
  const [local, rest] = splitProps(props, ["renderItem", "children"]);
  // 按标题认分组:过滤时分组与行的节点不重建,行为靠它们记高亮。
  const headings = createMemo(() => menu.sections().map((section) => section.heading ?? ""));
  return (
    <div data-part="frame">
      <div data-part="viewport">
        <div {...rest} {...domAttrs(commandMenuListAttrs(menu.id))}>
          <div data-part="highlight" aria-hidden="true" />
          <For each={headings()}>
            {(key, index) => {
              const section = createMemo(() => menu.sections().find((other) => (other.heading ?? "") === key));
              const heading = () => section()?.heading !== undefined;
              return (
                <div {...domAttrs(commandMenuGroupAttrs(menu.id, index(), heading()))}>
                  <Show when={heading()}>
                    <div {...domAttrs(commandMenuHeadingAttrs(menu.id, index()))}>{section()?.heading}</div>
                  </Show>
                  <For each={section()?.items}>{(item) => (local.renderItem ?? defaultItem)(item)}</For>
                </div>
              );
            }}
          </For>
          {local.children}
        </div>
      </div>
      <div data-part="scrollbar" aria-hidden="true">
        <div data-part="thumb" />
      </div>
    </div>
  );
}

export type CommandMenuItemProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "onSelect"> & {
  value: string;
  label: string;
  description?: string | undefined;
  icon?: JSX.Element;
  /** 只显示,不绑定。 */
  shortcut?: string | undefined;
  disabled?: boolean | undefined;
  destructive?: boolean | undefined;
  /** 缺省用数据里这一行的 `onSelect`。 */
  onSelect?: (() => void) | undefined;
};

export function CommandMenuItem(props: CommandMenuItemProps): JSX.Element {
  const menu = useCommandMenu();
  const itemId = createUniqueId();
  const [local, rest] = splitProps(props, [
    "value",
    "label",
    "description",
    "icon",
    "shortcut",
    "disabled",
    "destructive",
    "onSelect",
    "children",
    "ref",
  ]);
  const behavior = createBehavior(menuItemBehavior, () => ({
    onSelect: () => {
      (local.onSelect ?? menu.items().find((item) => item.value === local.value)?.onSelect)?.();
      menu.pick(local.value);
    },
  }));
  const icon = children(() => local.icon);
  const content = children(() => local.children);
  return (
    <div
      {...rest}
      {...domAttrs(
        commandMenuItemAttrs({
          id: itemId,
          value: local.value,
          label: local.label,
          disabled: local.disabled,
          destructive: local.destructive,
        }),
      )}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <Show when={icon()}>
        <span data-part="icon" aria-hidden="true">
          {icon()}
        </span>
      </Show>
      <span data-part="body">
        {content() ?? (
          <>
            <span data-part="label">{local.label}</span>
            <Show when={local.description}>
              <span data-part="description">{local.description}</span>
            </Show>
          </>
        )}
      </span>
      <Show when={local.shortcut}>
        {(keys) => <KbdGroup data-part="shortcut" keys={keys()} aria-hidden="true" />}
      </Show>
    </div>
  );
}

export type CommandMenuEmptyProps = JSX.HTMLAttributes<HTMLDivElement>;

export function CommandMenuEmpty(props: CommandMenuEmptyProps): JSX.Element {
  const { sections } = useCommandMenu();
  const [local, rest] = splitProps(props, ["children"]);
  return (
    <div {...rest} {...domAttrs(commandMenuEmptyAttrs())}>
      <Show when={sections().length === 0}>{local.children}</Show>
    </div>
  );
}

export type CommandMenuFooterProps = JSX.HTMLAttributes<HTMLDivElement> & {
  /** 替换内置的提示和动作名。 */
  hints?: readonly CommandMenuHint[];
};

export function CommandMenuFooter(props: CommandMenuFooterProps): JSX.Element {
  const menu = useCommandMenu();
  const [local, rest] = splitProps(props, ["hints", "children"]);
  const item = createMemo(() =>
    local.hints ? undefined : menu.items().find((other) => other.value === menu.active()),
  );
  const content = children(() => local.children);
  return (
    <div {...rest} data-part="footer">
      {content() ?? (
        <>
          <For each={local.hints ?? commandMenuHints({ tabs: menu.tabs(), dialog: menu.inDialog })}>
            {(hint) => (
              <span data-part="hint">
                {hint.label}
                <KbdGroup keys={hint.keys} />
              </span>
            )}
          </For>
          <Show when={item()}>
            {(current) => (
              <span data-part="action">
                <span data-part="action-label">{current().action ?? current().label}</span>
                <KbdGroup keys="enter" />
              </span>
            )}
          </Show>
        </>
      )}
    </div>
  );
}

export interface CommandMenuShortcutProps {
  keys: string | readonly string[];
}

export function CommandMenuShortcut(props: CommandMenuShortcutProps): JSX.Element {
  return <KbdGroup data-part="shortcut" keys={props.keys} />;
}

export interface CommandMenuDialogProps {
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  /** `null` 不绑定。 */
  shortcut?: string | null;
  shortcutScope?: Element | null;
  title?: string;
  description?: string;
  modal?: boolean;
  container?: HTMLElement | null;
  children?: JSX.Element;
}

export function CommandMenuDialog(props: CommandMenuDialogProps): JSX.Element {
  const [open, setOpen] = createControllable(
    () => props.open,
    props.defaultOpen ?? false,
    (next) => props.onOpenChange?.(next),
  );
  const outer = useContext(PortalContext);
  const shortcut = createBehavior(commandMenuShortcutBehavior, () => ({
    shortcut: props.shortcut === undefined ? "mod+k" : props.shortcut,
    open: open(),
    onOpenChange: setOpen,
    scope: props.shortcutScope,
  }));
  return (
    <>
      <span hidden ref={shortcut.ref} />
      <PortalContext.Provider value={props.container ?? outer}>
        <CommandDialogContext.Provider value={() => setOpen(false)}>
          <Dialog open={open()} onOpenChange={setOpen} modal={props.modal ?? true}>
            <DialogContent size="lg" showCloseButton={false} class={COMMAND_MENU_DIALOG}>
              <DialogTitle class={DIALOG_SR_ONLY}>{props.title ?? "Command menu"}</DialogTitle>
              <DialogDescription class={DIALOG_SR_ONLY}>
                {props.description ?? "Search for a command to run."}
              </DialogDescription>
              {props.children}
            </DialogContent>
          </Dialog>
        </CommandDialogContext.Provider>
      </PortalContext.Provider>
    </>
  );
}
