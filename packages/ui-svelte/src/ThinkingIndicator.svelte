<script lang="ts">
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/thinking-indicator.css";
  import {
    THINKING_LABEL,
    THINKING_WORDS,
    thinkingGlyph,
    thinkingIndicatorAttrs,
    thinkingIndicatorBehavior,
  } from "@zerx-ui/core/thinking-indicator";
  import { behavior } from "./adapter.svelte";
  import type { ThinkingIndicatorProps } from "./thinking-indicator";

  let { showIcon = true, size, class: className, ref = $bindable(), ...rest }: ThinkingIndicatorProps = $props();

  const attrs = $derived(thinkingIndicatorAttrs({ size }));
  const thinking = behavior(thinkingIndicatorBehavior, () => ({ showIcon }));
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach thinking}>
  <span data-part="sr">{THINKING_LABEL}</span>
  {#if showIcon}
    <svg data-part="glyph" viewBox="0 0 24 24" fill="none" aria-hidden="true">
      <path d={thinkingGlyph.rest}>
        <animate attributeName="d" {...thinkingGlyph.animate} />
      </path>
    </svg>
  {/if}
  <span data-part="words" aria-hidden="true">
    {#each THINKING_WORDS as word, index (word)}
      <span data-part="word" data-state={index === 0 ? "active" : undefined}><span data-zx-shimmer="">{word}</span></span>
    {/each}
  </span>
</div>
