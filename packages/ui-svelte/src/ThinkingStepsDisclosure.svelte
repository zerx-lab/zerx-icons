<script lang="ts">
  import { chevronRight } from "@zerx-ui/core/glyphs";
  import { thinkingStepsHeaderAttrs } from "@zerx-ui/core/thinking-steps";
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";
  import Icon from "./Icon.svelte";

  let {
    open,
    panelId,
    shimmer = false,
    meta,
    children,
    ...rest
  }: HTMLButtonAttributes & {
    open: boolean;
    panelId: string;
    shimmer?: boolean;
    meta?: string | Snippet;
    children: Snippet;
  } = $props();
</script>

<button {...rest} {...thinkingStepsHeaderAttrs({ open, panelId })}>
  <span data-part="label">
    <span data-part="sizer" aria-hidden="true">{@render children()}</span>
    <span data-part="title" data-zx-shimmer={shimmer ? "" : undefined}>{@render children()}</span>
  </span>
  {#if meta !== undefined}
    <span data-part="meta">{#if typeof meta === "function"}{@render meta()}{:else}{meta}{/if}</span>
  {/if}
  <Icon glyph={chevronRight} data-part="chevron" />
</button>
