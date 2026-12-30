<script lang="ts">
  import { comboboxSelection, createListController, normalizeItems } from "@zerx-ui/core/combobox";
  import { createItemLabel } from "@zerx-ui/core/menu";
  import { untrack } from "svelte";
  import { controllable } from "./adapter.svelte";
  import type { ComboboxProps } from "./combobox";
  import { comboboxContext } from "./context";

  let {
    items,
    multiple = false,
    value = $bindable(),
    defaultValue,
    onValueChange,
    open = $bindable(),
    defaultOpen = false,
    onOpenChange,
    filter,
    onCreate,
    createLabel = createItemLabel,
    hideSelected = false,
    disabled = false,
    name,
    required = false,
    size,
    children,
  }: ComboboxProps = $props();

  const uid = $props.id();
  const controller = createListController();
  const initial = untrack(() => comboboxSelection(defaultValue));
  const none: string[] = [];
  const raw = controllable<string | string[]>(
    () => value,
    (next) => {
      value = next;
    },
    () => defaultValue ?? (multiple ? none : ""),
    (next) => onValueChange?.(next),
  );
  const opened = controllable(
    () => open,
    (next) => {
      open = next;
    },
    () => defaultOpen,
    (next) => onOpenChange?.(next),
  );
  let draft = $state<string | null>(null);
  let query = $state("");
  const data = $derived(normalizeItems(items));
  const selected = $derived(comboboxSelection(raw.current));

  comboboxContext.set({
    controller,
    id: `zx-${uid}`,
    initial,
    get open() {
      return opened.current;
    },
    setOpen: (next) => {
      opened.current = next;
    },
    get size() {
      return size;
    },
    get disabled() {
      return disabled;
    },
    get items() {
      return data;
    },
    get multiple() {
      return multiple;
    },
    get selected() {
      return selected;
    },
    setSelected: (next) => {
      raw.current = multiple ? next : (next[0] ?? "");
    },
    get draft() {
      return draft;
    },
    setDraft: (next) => {
      draft = next;
    },
    get query() {
      return query;
    },
    setQuery: (next) => {
      query = next;
    },
    get filter() {
      return filter;
    },
    get onCreate() {
      return onCreate;
    },
    get createLabel() {
      return createLabel;
    },
    get hideSelected() {
      return hideSelected;
    },
    get name() {
      return name;
    },
    get required() {
      return required;
    },
  });
</script>

{@render children?.()}
