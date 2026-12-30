<script lang="ts">
  import type { SidebarDot } from "@zerx-ui/core/sidebar";
  import type { Snippet } from "svelte";

  /** 菜单行与子菜单行的内容。 */
  let {
    icon,
    children,
    trailing,
    dot,
    unread = false,
  }: {
    icon: Snippet | undefined;
    children: Snippet | undefined;
    trailing: Snippet | undefined;
    dot?: SidebarDot | undefined;
    unread?: boolean;
  } = $props();
</script>

{#if icon}
  <span data-part="icon" aria-hidden="true">{@render icon()}</span>
{:else if dot}
  <span data-part="icon" aria-hidden="true"><span data-part="dot" data-dot={dot}></span></span>
{/if}
{#if children}
  <span data-part="label">
    <span aria-hidden="true">{@render children()}</span>
    <span>{@render children()}</span>
  </span>
{/if}
{@render trailing?.()}
{#if unread}<span data-part="sr-only">, unread</span>{/if}
