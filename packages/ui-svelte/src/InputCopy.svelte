<script lang="ts">
  import { copy } from "@zerx-ui/core/glyphs";
  import {
    inputCopyActionAttrs,
    inputCopyAttrs,
    inputCopyBehavior,
    inputCopyButtonAttrs,
    inputCopyIdle,
    inputCopyItemAttrs,
    inputCopyLabelAttrs,
    inputCopyMarkAttrs,
    inputCopyMarks,
    inputCopySizerAttrs,
    inputCopyStatuses,
    inputCopySwapAttrs,
    inputCopyText,
    inputCopyTextAttrs,
    inputCopyValueAttrs,
  } from "@zerx-ui/core/input-copy";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/input-copy.css";
  import { behavior, type ChildProps } from "./adapter.svelte";
  import Icon from "./Icon.svelte";
  import type { InputCopyProps } from "./input-copy";
  import Tooltip from "./Tooltip.svelte";

  let {
    value,
    label,
    variant = "icon",
    align = "right",
    size,
    disabled = false,
    onCopy,
    class: className,
    ref = $bindable(),
    ...rest
  }: InputCopyProps = $props();

  const uid = $props.id();
  const id = `zx-${uid}`;
  const labelId = `${id}-label`;
  let status = $state.raw(inputCopyIdle);
  /** Tooltip 自己想要的开合。 */
  let wanted = $state(false);

  const copying = behavior(inputCopyBehavior, () => ({
    value,
    disabled,
    tooltipShown: status.tooltip ?? wanted,
    onCopy,
    onStateChange: (next) => {
      status = next;
    },
  }));
  const attrs = $derived(inputCopyAttrs({ variant, align, size, disabled }));
</script>

{#snippet text()}
  <span {...inputCopyValueAttrs()}><mark {...inputCopyMarkAttrs()}>{value}</mark></span>
{/snippet}

{#snippet action()}
  <span {...inputCopyActionAttrs()}>
    <span {...inputCopySwapAttrs()}>
      {#each inputCopyStatuses as item (item)}
        <span {...inputCopyItemAttrs(item)}>
          {#if item === "idle"}
            <Icon glyph={copy} />
          {:else}
            <svg
              viewBox={inputCopyMarks[item].viewBox}
              fill="none"
              stroke="currentColor"
              stroke-width={variant === "button" ? 2 : 1.5}
              stroke-linecap="round"
              stroke-linejoin="round"
              aria-hidden="true"
            >
              <path d={inputCopyMarks[item].path} pathLength="1" />
            </svg>
          {/if}
          {#if variant === "button"}
            <span {...inputCopyTextAttrs()}>
              <span {...inputCopySizerAttrs()}>{inputCopyText.copied}</span>
              <span>{inputCopyText[item]}</span>
            </span>
          {/if}
        </span>
      {/each}
    </span>
  </span>
{/snippet}

{#snippet button(props: ChildProps)}
  <button {...props} {...inputCopyButtonAttrs({ id, labelId: label ? labelId : undefined, disabled, status: status.status })}>
    {#if align === "left"}
      {@render action()}
      {@render text()}
    {:else}
      {@render text()}
      {@render action()}
    {/if}
  </button>
{/snippet}

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach copying}>
  {#if label}<span {...inputCopyLabelAttrs({ id: labelId })}>{label}</span>{/if}
  {#if variant === "icon"}
    <Tooltip
      content={status.hint}
      open={status.tooltip}
      onOpenChange={(next) => (wanted = next)}
      delayDuration={500}
      sideOffset={2}
    >
      {#snippet child(props)}
        {@render button(props)}
      {/snippet}
    </Tooltip>
  {:else}
    {@render button({})}
  {/if}
</div>
