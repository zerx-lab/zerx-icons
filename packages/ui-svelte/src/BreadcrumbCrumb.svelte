<script lang="ts">
  import { breadcrumbCrumbBehavior } from "@zerx-ui/core/breadcrumb";
  import type { Snippet } from "svelte";
  import { attachmentProps, behavior, mergeProps, type ChildProps } from "./adapter.svelte";
  import Tooltip from "./Tooltip.svelte";

  /** 有文字的一步包一层 tooltip,只在被截断且自己的菜单没开时放行。 */
  let {
    text,
    menuOpen = false,
    element,
  }: { text: Snippet | undefined; menuOpen?: boolean; element: Snippet<[ChildProps]> } = $props();

  let cut = $state(false);
  const attached = attachmentProps(
    behavior(breadcrumbCrumbBehavior, () => ({
      onCutChange: (next: boolean) => {
        cut = next;
      },
    })),
  );
</script>

{#if text}
  <Tooltip content={text} side="bottom" open={cut && !menuOpen ? undefined : false}>
    {#snippet child(tip)}
      {@render element(mergeProps(tip, attached))}
    {/snippet}
  </Tooltip>
{:else}
  {@render element(attached)}
{/if}
