<script lang="ts">
  import {
    autocompleteCompletion,
    autocompletePopup,
    autocompleteRows,
    createAutocompleteController,
  } from "@zerx-ui/core/autocomplete";
  import { normalizeItems } from "@zerx-ui/core/combobox";
  import { createSubscriber } from "svelte/reactivity";
  import { controllable } from "./adapter.svelte";
  import type { AutocompleteProps } from "./autocomplete";
  import { autocompleteContext } from "./context";

  let {
    items,
    value = $bindable(),
    defaultValue = "",
    onValueChange,
    filter,
    limit,
    inlineComplete = true,
    loading = false,
    disabled = false,
    open = $bindable(),
    defaultOpen = false,
    onOpenChange,
    size,
    children,
  }: AutocompleteProps = $props();

  const uid = $props.id();
  const controller = createAutocompleteController();
  const current = controllable(
    () => value,
    (next) => {
      value = next;
    },
    () => defaultValue,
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
  /** 输入法组合中的文字,否则 `null`。 */
  let draft = $state<string | null>(null);
  const data = $derived(normalizeItems(items));
  const rows = $derived(autocompleteRows({ items: data, query: current.current, filter, limit }));

  // 弹层在不在要看上一次的结果:加载中不打开空框,已经打开的保持不动。
  let memory = { shown: false, wasEmpty: false };
  const popup = $derived.by(() => {
    const next = autocompletePopup({
      open: opened.current && !disabled,
      query: current.current,
      rows: rows.rows.length,
      loading,
      wasShown: memory.shown,
      wasEmpty: memory.wasEmpty,
    });
    memory = next;
    return next;
  });

  const highlighted = createSubscriber((update) => controller.subscribe(update));
  const text = $derived(draft ?? current.current);
  const completion = $derived.by(() => {
    highlighted();
    return inlineComplete && popup.shown && draft === null
      ? autocompleteCompletion(text, rows.rows, controller.snapshot)
      : null;
  });

  autocompleteContext.set({
    controller,
    id: `zx-${uid}`,
    get open() {
      return opened.current;
    },
    setOpen: (next) => {
      opened.current = next;
    },
    get shown() {
      return popup.shown;
    },
    get empty() {
      return popup.empty;
    },
    get size() {
      return size;
    },
    get disabled() {
      return disabled;
    },
    get loading() {
      return loading;
    },
    get items() {
      return data;
    },
    get value() {
      return current.current;
    },
    setValue: (next) => {
      current.current = next;
    },
    get text() {
      return text;
    },
    setDraft: (next) => {
      draft = next;
    },
    get completion() {
      return completion;
    },
    get rows() {
      return rows;
    },
  });
</script>

{@render children?.()}
