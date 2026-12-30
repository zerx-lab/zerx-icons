<script lang="ts">
  import { sidebarMenuSubButtonAttrs } from "@zerx-ui/core/sidebar";
  import { mergeProps } from "./adapter.svelte";
  import type { SidebarMenuSubButtonProps } from "./sidebar";
  import SidebarRowContent from "./SidebarRowContent.svelte";

  let {
    size,
    icon,
    isActive,
    href,
    child,
    trailing,
    class: className,
    children,
    ref = $bindable(),
    ...rest
  }: SidebarMenuSubButtonProps = $props();

  const merged = $derived(
    mergeProps(rest, { ...sidebarMenuSubButtonAttrs({ isActive, size }) }, { class: className }),
  );
</script>

{#snippet content()}
  <SidebarRowContent {icon} {trailing} {children} />
{/snippet}

{#if child}
  {@render child(merged, content)}
{:else if href === undefined || href === null}
  <button bind:this={ref} {...merged} type="button">{@render content()}</button>
{:else}
  <a bind:this={ref} {...merged} {href}>{@render content()}</a>
{/if}
