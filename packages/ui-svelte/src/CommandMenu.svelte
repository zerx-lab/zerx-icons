<script lang="ts">
  import { commandMenuAttrs, commandMenuBehavior, commandMenuSections } from "@zerx-ui/core/command-menu";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/command-menu.css";
  import { behavior, controllable } from "./adapter.svelte";
  import type { CommandMenuProps } from "./command-menu";
  import { commandDialogContext, commandMenuContext } from "./context";

  let {
    items,
    onSelect,
    filter,
    query = $bindable(),
    defaultQuery = "",
    onQueryChange,
    suggestions,
    suggestionsLabel,
    closeOnSelect = true,
    size,
    children,
    class: className,
    ref = $bindable(),
    ...rest
  }: CommandMenuProps = $props();

  const uid = $props.id();
  /** 在 `CommandMenuDialog` 里时是它的关闭函数。 */
  const close = commandDialogContext.get();
  const current = controllable(
    () => query,
    (next) => {
      query = next;
    },
    () => defaultQuery,
    (next) => onQueryChange?.(next),
  );
  /** 输入法组合中的文字,否则 `null`。 */
  let draft = $state<string | null>(null);
  let active = $state<string | null>(null);
  let tabs = $state(false);
  const sections = $derived(
    commandMenuSections({ items, query: current.current, filter, suggestions, suggestionsLabel }),
  );

  commandMenuContext.set({
    id: `zx-${uid}`,
    inDialog: close !== undefined,
    get items() {
      return items;
    },
    get sections() {
      return sections;
    },
    get text() {
      return draft ?? current.current;
    },
    get active() {
      return active;
    },
    get tabs() {
      return tabs;
    },
    setTabs: (next) => {
      tabs = next;
    },
    pick: (value) => {
      const item = items.find((other) => other.value === value);
      if (item) onSelect?.(item);
      if (closeOnSelect) close?.();
    },
  });

  const root = behavior(commandMenuBehavior, () => ({
    inDialog: close !== undefined,
    onInput: (next: string, composing: boolean) => {
      draft = composing ? next : null;
      if (!composing) current.current = next;
    },
    onActiveChange: (next: string | null) => {
      active = next;
    },
  }));
  const attrs = $derived(commandMenuAttrs({ size }));
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach root}>
  {@render children?.()}
</div>
