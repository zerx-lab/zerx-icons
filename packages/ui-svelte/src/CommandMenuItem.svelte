<script lang="ts">
  import { commandMenuItemAttrs } from "@zerx-ui/core/command-menu";
  import { menuItemBehavior } from "@zerx-ui/core/menu";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/command-menu.css";
  import { behavior } from "./adapter.svelte";
  import type { CommandMenuItemProps } from "./command-menu";
  import { commandMenuContext } from "./context";
  import KbdGroup from "./KbdGroup.svelte";

  let {
    value,
    label,
    description,
    icon,
    shortcut,
    disabled,
    destructive,
    onSelect,
    children,
    ref = $bindable(),
    ...rest
  }: CommandMenuItemProps = $props();

  const menu = commandMenuContext.require("CommandMenuItem");
  const uid = $props.id();
  const itemId = `zx-${uid}`;
  const item = behavior(menuItemBehavior, () => ({
    onSelect: () => {
      (onSelect ?? menu.items.find((other) => other.value === value)?.onSelect)?.();
      menu.pick(value);
    },
  }));
  const attrs = $derived(commandMenuItemAttrs({ id: itemId, value, label, disabled, destructive }));
</script>

<div bind:this={ref} {...rest} {...attrs} {@attach item}>
  {#if icon}<span data-part="icon" aria-hidden="true">{@render icon()}</span>{/if}
  <span data-part="body">
    {#if children}
      {@render children()}
    {:else}
      <span data-part="label">{label}</span>
      {#if description}<span data-part="description">{description}</span>{/if}
    {/if}
  </span>
  {#if shortcut}<KbdGroup data-part="shortcut" keys={shortcut} aria-hidden="true" />{/if}
</div>
