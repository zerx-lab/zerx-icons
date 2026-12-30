<script lang="ts">
  import { chevronRight } from "@zerx-ui/core/glyphs";
  import { sidebarPart } from "@zerx-ui/core/sidebar";
  import { mergeProps } from "./adapter.svelte";
  import { sidebarGroupContext } from "./context";
  import Icon from "./Icon.svelte";
  import type { SidebarGroupLabelProps } from "./sidebar";

  let {
    child,
    trailing,
    onclick,
    class: className,
    children,
    ref = $bindable(),
    ...rest
  }: SidebarGroupLabelProps = $props();

  const context = sidebarGroupContext.get();
  const group = $derived(context?.current ?? null);
  const attrs = sidebarPart("group-label");

  function click(event: MouseEvent & { currentTarget: EventTarget & HTMLDivElement }): void {
    onclick?.(event);
    if (!event.defaultPrevented) group?.toggle();
  }

  const merged = $derived(
    mergeProps(rest, { ...attrs }, {
      class: className,
      "aria-expanded": group?.open,
      "aria-controls": group?.id,
      onclick: click,
    }),
  );
</script>

{#snippet content()}
  {#if children}<span data-part="group-text">{@render children()}</span>{/if}
  {@render trailing?.()}
  {#if group}
    <span data-part="group-chevron" aria-hidden="true"><Icon glyph={chevronRight} /></span>
  {/if}
{/snippet}

{#if child}
  {@render child(merged, content)}
{:else}
  <svelte:element this={group ? "button" : "div"} bind:this={ref} {...merged} type={group ? "button" : undefined}>
    {@render content()}
  </svelte:element>
{/if}
