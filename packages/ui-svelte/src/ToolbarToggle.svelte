<script lang="ts">
  import { toolbarToggleAttrs } from "@zerx-ui/core/toolbar";
  import { controllable, mergeProps } from "./adapter.svelte";
  import { toolbarGroupContext } from "./context";
  import type { ToolbarToggleProps } from "./toolbar";
  import ToolbarButton from "./ToolbarButton.svelte";

  let {
    pressed = $bindable(),
    defaultPressed = false,
    onPressedChange,
    value,
    onclick,
    onClick,
    ref = $bindable(),
    ...rest
  }: ToolbarToggleProps = $props();

  const group = toolbarGroupContext.get();
  const own = controllable(
    () => pressed,
    (next) => {
      pressed = next;
    },
    () => defaultPressed,
    (next) => onPressedChange?.(next),
  );
  const grouped = $derived(value === undefined ? null : (group?.current ?? null));
  const on = $derived(grouped ? grouped.values.includes(value as string) : own.current);

  function click(event: Parameters<NonNullable<ToolbarToggleProps["onclick"]>>[0]): void {
    onclick?.(event);
    onClick?.();
    if (event.defaultPrevented) return;
    if (grouped) grouped.toggle(value as string);
    else own.current = !on;
  }
</script>

<ToolbarButton
  bind:ref
  {...mergeProps(rest, { ...toolbarToggleAttrs({ type: grouped?.type, pressed: on }) })}
  active={on}
  onclick={click}
/>
