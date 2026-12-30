<script lang="ts">
  import { accordionValues } from "@zerx-ui/core/accordion";
  import { toolbarGroupAttrs, toolbarGroupToggle } from "@zerx-ui/core/toolbar";
  import { controllable } from "./adapter.svelte";
  import { toolbarGroupContext } from "./context";
  import type { ToolbarGroupProps, ToolbarGroupValue } from "./toolbar";

  let {
    type,
    value = $bindable(),
    defaultValue,
    onValueChange,
    label,
    children,
    ref = $bindable(),
    ...rest
  }: ToolbarGroupProps = $props();

  const current = controllable<string | readonly string[]>(
    () => value,
    (next) => {
      value = next;
    },
    () => defaultValue ?? "",
    (next) => onValueChange?.(next as string | string[]),
  );
  const values = $derived(accordionValues(current.current));

  const group: ToolbarGroupValue = {
    get type() {
      return type ?? "multiple";
    },
    get values() {
      return values;
    },
    toggle(item) {
      if (!type) return;
      const next = toolbarGroupToggle(values, item, type);
      if (next) current.current = type === "single" ? (next[0] ?? "") : next;
    },
  };
  // 没给 `type` 的组只分组,不管开关状态。
  toolbarGroupContext.set({
    get current() {
      return type ? group : null;
    },
  });
</script>

<div bind:this={ref} {...rest} {...toolbarGroupAttrs({ type, label })}>
  {@render children?.()}
</div>
