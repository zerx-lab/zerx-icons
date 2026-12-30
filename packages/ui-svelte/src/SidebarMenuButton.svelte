<script lang="ts">
  import { sidebarDot, sidebarMenuButtonAttrs } from "@zerx-ui/core/sidebar";
  import { mergeProps } from "./adapter.svelte";
  import type { SidebarMenuButtonProps } from "./sidebar";
  import SidebarRowContent from "./SidebarRowContent.svelte";

  let {
    isActive,
    icon,
    status,
    dot,
    size,
    variant,
    disabled,
    child,
    trailing,
    onclick,
    class: className,
    children,
    ref = $bindable(),
    ...rest
  }: SidebarMenuButtonProps = $props();

  function click(event: MouseEvent & { currentTarget: EventTarget & HTMLButtonElement }): void {
    if (disabled) event.preventDefault();
    else onclick?.(event);
  }

  const merged = $derived(
    mergeProps(rest, { ...sidebarMenuButtonAttrs({ isActive, status, size, variant, disabled }) }, {
      class: className,
      onclick: click,
    }),
  );
</script>

{#snippet content()}
  <SidebarRowContent {icon} {trailing} {children} dot={sidebarDot(status, dot)} unread={status === "unread"} />
{/snippet}

{#if child}
  {@render child(merged, content)}
{:else}
  <button bind:this={ref} {...merged} type="button">{@render content()}</button>
{/if}
