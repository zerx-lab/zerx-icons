<script lang="ts">
  import { chevronDown, close, cornerDownLeft, pencil } from "@zerx-ui/core/glyphs";
  import { queuedMessageText } from "@zerx-ui/core/input-message";
  import {
    queuedCardAttrs,
    queuedStackAttrs,
    queuedStackBehavior,
    queuedStackLabel,
  } from "@zerx-ui/core/queued-stack";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/queued-stack.css";
  import { behavior } from "./adapter.svelte";
  import FileThumbnail from "./FileThumbnail.svelte";
  import Icon from "./Icon.svelte";
  import { createExiting } from "./list.svelte";
  import type { QueuedStackProps } from "./queued-stack";
  import Tooltip from "./Tooltip.svelte";
  import TooltipGroup from "./TooltipGroup.svelte";

  let {
    queue = $bindable(),
    onQueueChange,
    onEdit,
    onRemove,
    bottom = 0,
    morphToMessage,
    size,
    class: className,
    style,
    ref = $bindable(),
    ...rest
  }: QueuedStackProps = $props();

  const waiting = createExiting(
    () => queue,
    (item) => item.id,
  );
  const stacking = behavior(queuedStackBehavior, () => {
    // 删掉的卡退场后 DOM 才少一张,这时也要 update。
    void waiting.entries;
    return {
      queue,
      onQueueChange: (next) => {
        queue = next;
        onQueueChange?.(next);
      },
      onEdit,
      onRemove,
      morphToMessage,
      onExitComplete: waiting.remove,
    };
  });
  /** 退场中的卡沿用下一张的下标。 */
  const cards = $derived.by(() => {
    let index = 0;
    return waiting.entries.map((entry) => ({
      entry,
      index: entry.exiting ? index : index++,
      text: queuedMessageText(entry.item),
    }));
  });
  const count = $derived(queue.length);
  const attrs = $derived(queuedStackAttrs({ size }));
</script>

<div
  bind:this={ref}
  {...rest}
  {...attrs}
  class={[attrs.class, className]}
  style={`inset-block-end: ${bottom}px; ${style ?? ""}`}
  {@attach stacking}
>
  <TooltipGroup>
    <div data-part="stack">
      <div data-part="slot">
        <span data-part="total" aria-hidden="true">{count}</span>
        <Tooltip content={queuedStackLabel(count)} side="left">
          {#snippet child(props)}
            <span {...props} data-part="indicator"><Icon glyph={cornerDownLeft} strokeWidth={2} /></span>
          {/snippet}
        </Tooltip>
        <Tooltip content="Collapse" side="left">
          {#snippet child(props)}
            <button {...props} type="button" data-part="collapse-stack" aria-label="Collapse queued messages">
              <Icon glyph={chevronDown} />
            </button>
          {/snippet}
        </Tooltip>
      </div>
      {#each cards as { entry: { key, item, exiting }, index, text } (key)}
        <div {...queuedCardAttrs({ item, index, count })} data-exiting={exiting ? "" : undefined}>
          {#if item.files.length > 0}
            <span data-part="card-files">
              {#each item.files.slice(0, 3) as file, position (position)}
                <FileThumbnail {file} />
              {/each}
              {#if item.files.length > 3}<span data-part="more">+{item.files.length - 3}</span>{/if}
            </span>
          {/if}
          <span data-part="card-text" dir="auto">{text}</span>
          <span data-part="card-actions">
            <Tooltip content="Edit" side="top">
              {#snippet child(props)}
                <button {...props} type="button" data-part="card-edit" aria-label={`Edit queued message: ${text}`}>
                  <Icon glyph={pencil} />
                </button>
              {/snippet}
            </Tooltip>
            <Tooltip content="Remove" side="top">
              {#snippet child(props)}
                <button {...props} type="button" data-part="card-remove" aria-label={`Remove queued message: ${text}`}>
                  <Icon glyph={close} />
                </button>
              {/snippet}
            </Tooltip>
          </span>
        </div>
      {/each}
    </div>
  </TooltipGroup>
</div>
