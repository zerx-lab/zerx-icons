<script lang="ts">
  import { createMenu } from "@zerx-ui/core/menu";
  import { SvelteSet } from "svelte/reactivity";
  import { controllable } from "./adapter.svelte";
  import { menuOwnerContext, selectContext, type SelectEntry } from "./context";
  import type { SelectProps } from "./select";

  let {
    value = $bindable(),
    defaultValue = "",
    onValueChange,
    open = $bindable(),
    defaultOpen = false,
    onOpenChange,
    disabled = false,
    name,
    required = false,
    size,
    children,
  }: SelectProps = $props();

  const uid = $props.id();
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
  const entries = new SvelteSet<SelectEntry>();

  menuOwnerContext.set({
    menu: createMenu(),
    id: `zx-${uid}`,
    get open() {
      return opened.current;
    },
    get disabled() {
      return disabled;
    },
    get size() {
      return size;
    },
    setOpen: (next) => {
      opened.current = next;
    },
  });
  selectContext.set({
    get value() {
      return current.current;
    },
    setValue: (next) => {
      current.current = next;
    },
    get initial() {
      return defaultValue;
    },
    get name() {
      return name;
    },
    get required() {
      return required;
    },
    register: (entry) => {
      entries.add(entry);
      return () => void entries.delete(entry);
    },
    find: (wanted) => {
      for (const entry of entries) if (entry.value === wanted) return entry;
      return undefined;
    },
    // 挂载顺序不等于显示顺序(中途插入的选项),读的时候按节点位置排。
    items: () =>
      [...entries].sort((a, b) => (a.node.compareDocumentPosition(b.node) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1)),
  });
</script>

{@render children?.()}
