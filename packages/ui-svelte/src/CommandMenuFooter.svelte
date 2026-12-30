<script lang="ts">
  import { commandMenuHints } from "@zerx-ui/core/command-menu";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/command-menu.css";
  import type { CommandMenuFooterProps } from "./command-menu";
  import { commandMenuContext } from "./context";
  import KbdGroup from "./KbdGroup.svelte";

  let { hints, children, ref = $bindable(), ...rest }: CommandMenuFooterProps = $props();

  const menu = commandMenuContext.require("CommandMenuFooter");
  const item = $derived(hints ? undefined : menu.items.find((other) => other.value === menu.active));
</script>

<div bind:this={ref} {...rest} data-part="footer">
  {#if children}
    {@render children()}
  {:else}
    {#each hints ?? commandMenuHints({ tabs: menu.tabs, dialog: menu.inDialog }) as hint (hint.label)}
      <span data-part="hint">{hint.label}<KbdGroup keys={hint.keys} /></span>
    {/each}
    {#if item}
      <span data-part="action">
        <span data-part="action-label">{item.action ?? item.label}</span>
        <KbdGroup keys="enter" />
      </span>
    {/if}
  {/if}
</div>
