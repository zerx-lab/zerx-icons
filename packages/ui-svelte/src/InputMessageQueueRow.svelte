<script lang="ts">
  import { close, image } from "@zerx-ui/core/glyphs";
  import {
    queuedMessageText,
    queuedRowAttrs,
    queuedRowEnter,
    type QueuedMessage,
  } from "@zerx-ui/core/input-message";
  import * as layout from "@zerx-ui/core/primitives/layout";
  import { behavior } from "./adapter.svelte";
  import Icon from "./Icon.svelte";

  let {
    entry,
    index,
    count,
    onExited,
  }: {
    entry: layout.ListEntry<QueuedMessage>;
    index: number;
    count: number;
    onExited: (key: string) => void;
  } = $props();

  const entering = behavior(layout.itemBehavior, () => ({
    ...queuedRowEnter,
    exiting: entry.exiting,
    onExitComplete: () => onExited(entry.key),
  }));
  const item = $derived(entry.item);
  const text = $derived(queuedMessageText(item));
</script>

<div {...queuedRowAttrs({ item, index, count })} {@attach entering}>
  {#if item.files.length > 0}
    <span data-part="queue-files">
      <Icon glyph={image} />
      {item.text ? item.files.length : ""}
    </span>
  {/if}
  <span data-part="queue-text" dir="auto">{text}</span>
  <button type="button" data-part="queue-remove" aria-label={`Remove queued message: ${text}`}>
    <Icon glyph={close} strokeWidth={2} />
  </button>
</div>
