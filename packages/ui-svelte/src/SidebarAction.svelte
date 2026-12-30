<script lang="ts">
  import { sidebarPart } from "@zerx-ui/core/sidebar";
  import { mergeProps, type ChildProps } from "./adapter.svelte";
  import type { SidebarGroupActionProps } from "./sidebar";
  import Tooltip from "./Tooltip.svelte";

  /** 分区与行的 24px 动作按钮。有下拉菜单的不挂 tooltip。 */
  let {
    name,
    label,
    child,
    onclick,
    class: className,
    children,
    ref = $bindable(),
    ...rest
  }: SidebarGroupActionProps & { name: "group-action" | "menu-action"; "data-show-on-hover"?: "" | undefined } = $props();

  function click(event: MouseEvent & { currentTarget: EventTarget & HTMLButtonElement }): void {
    event.stopPropagation();
    onclick?.(event);
  }

  const merged = $derived(
    mergeProps(rest, { ...sidebarPart(name) }, { "aria-label": label, class: className, onclick: click }),
  );
</script>

{#snippet element(tip: ChildProps)}
  {#if child}
    {@render child(mergeProps(tip, merged))}
  {:else}
    <button bind:this={ref} type="button" {...mergeProps(tip, merged)}>{@render children?.()}</button>
  {/if}
{/snippet}

{#if label === undefined || rest["aria-haspopup"]}
  {@render element({})}
{:else}
  <Tooltip content={label}>
    {#snippet child(tip)}
      {@render element(tip)}
    {/snippet}
  </Tooltip>
{/if}
