<script lang="ts">
  import { kbdAttrs, kbdGroupAttrs } from "@zerx-ui/core/kbd";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/tooltip.css";
  import {
    tooltipBubbleAttrs,
    tooltipContentAttrs,
    tooltipContentBehavior,
    tooltipLabelAttrs,
    tooltipPositionerAttrs,
    tooltipPreviousAttrs,
    tooltipShortcutKeys,
    tooltipTextAttrs,
    tooltipTriggerAttrs,
    tooltipTriggerBehavior,
  } from "@zerx-ui/core/tooltip";
  import { attachmentProps, behavior, createHeld, mergeProps } from "./adapter.svelte";
  import { tooltipContext } from "./context";
  import Portal from "./Portal.svelte";
  import type { TooltipProps } from "./tooltip";

  let {
    content,
    child,
    shortcut,
    side = "top",
    sideOffset = 8,
    delayDuration,
    followCursor,
    hoverable = true,
    open,
    onOpenChange,
  }: TooltipProps = $props();

  const scope = tooltipContext.get() ?? null;
  const group = scope?.group === true;
  const uid = $props.id();
  const id = `zx-tooltip-${uid}`;

  // 悬停与焦点想要的状态;`open` 传了就以它为准,所以不写回 prop。
  let wanted = $state(false);
  const shown = $derived(open ?? wanted);
  const held = createHeld(() => shown);
  let anchor = $state.raw<HTMLElement | null>(null);
  const getAnchor = () => anchor;

  function setWanted(next: boolean): void {
    wanted = next;
    onOpenChange?.(next);
  }

  const triggering = behavior(tooltipTriggerBehavior, () => ({
    open: shown,
    onOpenChange: setWanted,
    delayDuration,
    hoverable,
    scope,
  }));
  const attached = attachmentProps<HTMLElement>((node) => {
    anchor = node;
    return triggering(node);
  });
  const triggerProps = $derived(mergeProps({ ...tooltipTriggerAttrs({ open: shown, id, shortcut }) }, attached));

  const bubble = behavior(tooltipContentBehavior, () => ({
    open: shown,
    anchor: getAnchor,
    side,
    sideOffset,
    followCursor,
    scope,
    onExitComplete: held.release,
  }));
  const keys = $derived(tooltipShortcutKeys(shortcut));
</script>

{#snippet body()}
  {#if typeof content === "string"}{content}{:else}{@render content()}{/if}
{/snippet}

{@render child(triggerProps)}

{#if held.mounted && anchor}
  <Portal>
    <div {...tooltipPositionerAttrs({ group, hoverable })} {@attach bubble}>
      <div {...tooltipContentAttrs({ id })}>
        <div {...tooltipBubbleAttrs()}></div>
        <div {...tooltipLabelAttrs({ shortcut })}>
          {#if keys.length}
            <span {...tooltipTextAttrs()}>{@render body()}</span>
            <span {...kbdGroupAttrs()} dir="ltr" aria-hidden="true">
              {#each keys as cap, index (`${cap}-${index}`)}
                <kbd {...kbdAttrs({ tone: "inverted", text: cap })}>{cap}</kbd>
              {/each}
            </span>
          {:else}
            {@render body()}
          {/if}
        </div>
        <div {...tooltipPreviousAttrs()}></div>
      </div>
    </div>
  </Portal>
{/if}
