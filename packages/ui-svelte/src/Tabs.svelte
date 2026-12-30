<script lang="ts">
  import { controllable } from "./adapter.svelte";
  import { tabsContext } from "./context";
  import type { TabsProps } from "./tabs";

  let {
    value = $bindable(),
    defaultValue,
    onValueChange,
    activeLabel = false,
    size,
    children,
  }: TabsProps = $props();

  const uid = $props.id();
  // 非受控且没给初值时记下第一个 tab,不写回 `value`,不触发 `onValueChange`。
  let fallback = $state<string>();
  const selected = controllable<string | undefined>(
    () => value,
    (next) => {
      value = next;
    },
    () => defaultValue ?? fallback,
    (next) => {
      if (next !== undefined) onValueChange?.(next);
    },
  );

  tabsContext.set({
    baseId: `zx-${uid}`,
    get value() {
      return selected.current;
    },
    get activeLabel() {
      return activeLabel;
    },
    get size() {
      return size;
    },
    setValue: (next) => {
      selected.current = next;
    },
    setFallback: (next) => {
      fallback ??= next;
    },
  });
</script>

{@render children?.()}
