<script lang="ts">
  import {
    thinkingStepAttrs,
    thinkingStepBehavior,
    thinkingStepBodyAttrs,
    thinkingStepsHref,
  } from "@zerx-ui/core/thinking-steps";
  import { behavior } from "./adapter.svelte";
  import type { ThinkingStepProps } from "./thinking-steps";

  let {
    label,
    icon,
    showIcon = true,
    description,
    meta,
    href,
    status = "complete",
    delay,
    isLast = false,
    children,
  }: ThinkingStepProps = $props();

  const link = $derived(thinkingStepsHref(href));
  const revealing = behavior(thinkingStepBehavior, () => ({ delay }));
</script>

{#if status !== "pending"}
  <div {...thinkingStepAttrs()} {@attach revealing}>
    <div data-part="collapse-content">
      <div {...thinkingStepBodyAttrs({ status })}>
        <span data-part="rail" aria-hidden="true">
          {#if showIcon && icon}<span data-part="icon">{@render icon()}</span>{:else}<span data-part="dot"></span>{/if}
          {#if !isLast}<span data-part="connector"></span>{/if}
        </span>
        <div data-part="column">
          <div data-part="line">
            <span data-part="step-label" data-zx-shimmer={status === "active" ? "" : undefined}>
              {#if link}<a data-part="link" href={link} target="_blank" rel="noreferrer">{label}<span data-part="sr">{" (opens in a new tab)"}</span></a>{:else}{label}{/if}{#if status === "active"}…{/if}
            </span>
            {#if meta !== undefined}
              <span data-part="meta">{#if typeof meta === "function"}{@render meta()}{:else}{meta}{/if}</span>
            {/if}
          </div>
          {#if description}<div data-part="description">{description}</div>{/if}
          {@render children?.()}
        </div>
      </div>
    </div>
  </div>
{/if}
