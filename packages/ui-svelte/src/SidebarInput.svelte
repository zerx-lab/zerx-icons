<script lang="ts">
  import { sidebarPart } from "@zerx-ui/core/sidebar";
  import { untrack } from "svelte";
  import type { SidebarInputProps } from "./sidebar";
  import { textValue } from "./text-value.svelte";

  let {
    value = $bindable(),
    defaultValue,
    onValueChange,
    class: className,
    ref = $bindable(),
    ...rest
  }: SidebarInputProps = $props();

  const attrs = sidebarPart("input");
  const initial = untrack(() => value ?? defaultValue);
  const text = textValue(
    () => value,
    (next) => {
      value = next;
      onValueChange?.(next);
    },
  );
</script>

<input bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} defaultValue={initial} {@attach text} />
