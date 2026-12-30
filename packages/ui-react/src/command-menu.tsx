import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/command-menu.css";
import { cx } from "@zerx-ui/core/attrs";
import type { BehaviorFactory } from "@zerx-ui/core/behavior";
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
  type CommandMenuShortcutOptions,
  type CommandMenuSize,
} from "@zerx-ui/core/command-menu";
import { DIALOG_SR_ONLY } from "@zerx-ui/core/dialog";
import { search } from "@zerx-ui/core/glyphs";
import { menuItemBehavior } from "@zerx-ui/core/menu";
import {
  createContext,
  Fragment,
  useContext,
  useId,
  useLayoutEffect,
  useState,
  type ComponentPropsWithRef,
  type InputHTMLAttributes,
  type ReactNode,
} from "react";
import { PortalContext, reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "./dialog.tsx";
import { Icon } from "./icon.tsx";
import { KbdGroup } from "./kbd.tsx";
import { Tabs, TabsItem, TabsList } from "./tabs.tsx";

export type { CommandMenuHint, CommandMenuSize } from "@zerx-ui/core/command-menu";
export { ShortcutPlatform as CommandMenuPlatform } from "./kbd.tsx";

export type CommandMenuItemData = ItemData<ReactNode>;

interface CommandMenuState {
  id: string;
  items: readonly CommandMenuItemData[];
  sections: CommandMenuSection<CommandMenuItemData>[];
  /** 框里显示的文字。 */
  text: string;
  /** 高亮行的 `value`。 */
  active: string | null;
  /** 有页签行。 */
  tabs: boolean;
  setTabs: (tabs: boolean) => void;
  /** 在对话框里。 */
  inDialog: boolean;
  pick: (value: string) => void;
}

const CommandMenuContext = createContext<CommandMenuState | null>(null);

/** 在 `CommandMenuDialog` 里时是它的关闭函数。 */
const CommandDialogContext = createContext<(() => void) | null>(null);

function useCommandMenu(): CommandMenuState {
  const context = useContext(CommandMenuContext);
  if (!context) throw new Error("CommandMenu 的部件要放在 <CommandMenu> 里");
  return context;
}

export interface CommandMenuProps extends Omit<ComponentPropsWithRef<"div">, "onSelect"> {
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
}

export function CommandMenu({
  items,
  onSelect,
  filter,
  query: queryProp,
  defaultQuery = "",
  onQueryChange,
  suggestions,
  suggestionsLabel,
  closeOnSelect = true,
  size,
  className,
  ref,
  ...props
}: CommandMenuProps): ReactNode {
  const id = useId();
  const close = useContext(CommandDialogContext);
  const [query, setQuery] = useControllable(queryProp, defaultQuery, onQueryChange);
  const [draft, setDraft] = useState<string | null>(null);
  const [active, setActive] = useState<string | null>(null);
  const [tabs, setTabs] = useState(false);
  const [behaviorRef] = useBehavior(commandMenuBehavior, {
    inDialog: close !== null,
    onInput: (next, composing) => {
      setDraft(composing ? next : null);
      if (!composing) setQuery(next);
    },
    onActiveChange: setActive,
  });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(commandMenuAttrs({ size }));
  const state: CommandMenuState = {
    id,
    items,
    sections: commandMenuSections({ items, query, filter, suggestions, suggestionsLabel }),
    text: draft ?? query,
    active,
    tabs,
    setTabs,
    inDialog: close !== null,
    pick: (value) => {
      const item = items.find((other) => other.value === value);
      if (item) onSelect?.(item);
      if (closeOnSelect) close?.();
    },
  };
  return (
    <CommandMenuContext value={state}>
      <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef} />
    </CommandMenuContext>
  );
}

export interface CommandMenuInputProps
  extends Omit<InputHTMLAttributes<HTMLInputElement>, "value" | "defaultValue" | "size" | "type" | "children"> {
  /** `null` 不显示图标。 */
  icon?: ReactNode;
}

/** 文字由行为上报,这里只为了让 React 认它是受控的。 */
const ignore = () => {};

export function CommandMenuInput({
  placeholder = commandMenuPlaceholder,
  icon,
  ...props
}: CommandMenuInputProps): ReactNode {
  const { id, text, inDialog } = useCommandMenu();
  return (
    <div {...reactProps(commandMenuInputRowAttrs())}>
      {icon !== null && (
        <span data-part="icon" aria-hidden="true">
          {icon ?? <Icon glyph={search} />}
        </span>
      )}
      <input
        autoComplete="off"
        autoCorrect="off"
        autoCapitalize="off"
        spellCheck={false}
        {...props}
        {...reactProps(commandMenuInputAttrs({ id, autoFocus: inDialog }))}
        type="text"
        placeholder={placeholder}
        value={text}
        onChange={ignore}
      />
    </div>
  );
}

export interface CommandMenuTab {
  value: string;
  label: string;
  icon?: ReactNode;
}

export interface CommandMenuTabsProps {
  tabs: readonly CommandMenuTab[];
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  children?: ReactNode;
}

export function CommandMenuTabs({
  tabs,
  value,
  defaultValue = tabs[0]?.value,
  onValueChange,
  children,
}: CommandMenuTabsProps): ReactNode {
  const { setTabs } = useCommandMenu();
  // 页脚的 `Tabs ← →` 提示看它在不在。
  useLayoutEffect(() => {
    setTabs(true);
    return () => setTabs(false);
  }, [setTabs]);
  return (
    <div data-part="tabs" data-zx-size="compact">
      <Tabs value={value} defaultValue={defaultValue} onValueChange={onValueChange} size="compact">
        <TabsList ariaLabel="Command categories">
          {tabs.map((tab) => (
            <TabsItem key={tab.value} value={tab.value} label={tab.label} icon={tab.icon} />
          ))}
        </TabsList>
      </Tabs>
      {children}
    </div>
  );
}

export type CommandMenuFiltersProps = ComponentPropsWithRef<"div">;

export function CommandMenuFilters(props: CommandMenuFiltersProps): ReactNode {
  return <div {...props} data-part="filters" data-zx-size="compact" />;
}

export interface CommandMenuListProps extends ComponentPropsWithRef<"div"> {
  renderItem?: (item: CommandMenuItemData) => ReactNode;
}

function defaultItem(item: CommandMenuItemData): ReactNode {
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

export function CommandMenuList({ renderItem = defaultItem, children, ...props }: CommandMenuListProps): ReactNode {
  const { id, sections } = useCommandMenu();
  return (
    <div data-part="frame">
      <div data-part="viewport">
        <div {...props} {...reactProps(commandMenuListAttrs(id))}>
          <div data-part="highlight" aria-hidden="true" />
          {sections.map((section, index) => {
            const heading = section.heading !== undefined;
            return (
              <div key={section.heading ?? ""} {...reactProps(commandMenuGroupAttrs(id, index, heading))}>
                {heading && <div {...reactProps(commandMenuHeadingAttrs(id, index))}>{section.heading}</div>}
                {section.items.map((item) => (
                  <Fragment key={item.value}>{renderItem(item)}</Fragment>
                ))}
              </div>
            );
          })}
          {children}
        </div>
      </div>
      <div data-part="scrollbar" aria-hidden="true">
        <div data-part="thumb" />
      </div>
    </div>
  );
}

export interface CommandMenuItemProps extends Omit<ComponentPropsWithRef<"div">, "onSelect"> {
  value: string;
  label: string;
  description?: string | undefined;
  icon?: ReactNode;
  /** 只显示,不绑定。 */
  shortcut?: string | undefined;
  disabled?: boolean | undefined;
  destructive?: boolean | undefined;
  /** 缺省用数据里这一行的 `onSelect`。 */
  onSelect?: (() => void) | undefined;
}

export function CommandMenuItem({
  value,
  label,
  description,
  icon,
  shortcut,
  disabled,
  destructive,
  onSelect,
  children,
  ref,
  ...props
}: CommandMenuItemProps): ReactNode {
  const menu = useCommandMenu();
  const itemId = useId();
  const [behaviorRef] = useBehavior(menuItemBehavior, {
    onSelect: () => {
      (onSelect ?? menu.items.find((item) => item.value === value)?.onSelect)?.();
      menu.pick(value);
    },
  });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(commandMenuItemAttrs({ id: itemId, value, label, disabled, destructive }));
  return (
    <div {...props} {...attrs} ref={rootRef}>
      {Boolean(icon) && (
        <span data-part="icon" aria-hidden="true">
          {icon}
        </span>
      )}
      <span data-part="body">
        {children ?? (
          <>
            <span data-part="label">{label}</span>
            {Boolean(description) && <span data-part="description">{description}</span>}
          </>
        )}
      </span>
      {Boolean(shortcut) && <KbdGroup data-part="shortcut" keys={shortcut as string} aria-hidden="true" />}
    </div>
  );
}

export type CommandMenuEmptyProps = ComponentPropsWithRef<"div">;

export function CommandMenuEmpty({ children, ...props }: CommandMenuEmptyProps): ReactNode {
  const { sections } = useCommandMenu();
  return (
    <div {...props} {...reactProps(commandMenuEmptyAttrs())}>
      {sections.length === 0 ? children : null}
    </div>
  );
}

export interface CommandMenuFooterProps extends ComponentPropsWithRef<"div"> {
  /** 替换内置的提示和动作名。 */
  hints?: readonly CommandMenuHint[];
}

export function CommandMenuFooter({ hints, children, ...props }: CommandMenuFooterProps): ReactNode {
  const menu = useCommandMenu();
  const item = hints ? undefined : menu.items.find((other) => other.value === menu.active);
  return (
    <div {...props} data-part="footer">
      {children ?? (
        <>
          {(hints ?? commandMenuHints({ tabs: menu.tabs, dialog: menu.inDialog })).map((hint) => (
            <span key={hint.label} data-part="hint">
              {hint.label}
              <KbdGroup keys={hint.keys} />
            </span>
          ))}
          {item && (
            <span data-part="action">
              <span data-part="action-label">{item.action ?? item.label}</span>
              <KbdGroup keys="enter" />
            </span>
          )}
        </>
      )}
    </div>
  );
}

export interface CommandMenuShortcutProps {
  keys: string | readonly string[];
}

export function CommandMenuShortcut({ keys }: CommandMenuShortcutProps): ReactNode {
  return <KbdGroup data-part="shortcut" keys={keys} />;
}

const shortcutBehavior: BehaviorFactory<Element, CommandMenuShortcutOptions> = commandMenuShortcutBehavior;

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
  children?: ReactNode;
}

export function CommandMenuDialog({
  open: openProp,
  defaultOpen = false,
  onOpenChange,
  shortcut = "mod+k",
  shortcutScope,
  title = "Command menu",
  description = "Search for a command to run.",
  modal = true,
  container,
  children,
}: CommandMenuDialogProps): ReactNode {
  const [open, setOpen] = useControllable(openProp, defaultOpen, onOpenChange);
  const outer = useContext(PortalContext);
  const [anchorRef] = useBehavior(shortcutBehavior, { shortcut, open, onOpenChange: setOpen, scope: shortcutScope });
  return (
    <>
      <span hidden ref={anchorRef} />
      <PortalContext value={container ?? outer}>
        <CommandDialogContext value={() => setOpen(false)}>
          <Dialog open={open} onOpenChange={setOpen} modal={modal}>
            <DialogContent size="lg" showCloseButton={false} className={COMMAND_MENU_DIALOG}>
              <DialogTitle className={DIALOG_SR_ONLY}>{title}</DialogTitle>
              <DialogDescription className={DIALOG_SR_ONLY}>{description}</DialogDescription>
              {children}
            </DialogContent>
          </Dialog>
        </CommandDialogContext>
      </PortalContext>
    </>
  );
}
