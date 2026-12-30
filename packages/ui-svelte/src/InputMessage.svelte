<script lang="ts">
  import { cx } from "@zerx-ui/core/attrs";
  import { arrowUp } from "@zerx-ui/core/glyphs";
  import {
    inputMessageAttrs,
    inputMessageBehavior,
    inputMessagePlaceholder,
    inputMessageSend,
    type QueuedMessage,
  } from "@zerx-ui/core/input-message";
  import * as layout from "@zerx-ui/core/primitives/layout";
  import * as swap from "@zerx-ui/core/primitives/swap";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/input-message.css";
  import { untrack } from "svelte";
  import { behavior, controllable } from "./adapter.svelte";
  import { surfaceContext } from "./context";
  import Icon from "./Icon.svelte";
  import type { InputMessageProps } from "./input-message";
  import InputMessageAttachments from "./InputMessageAttachments.svelte";
  import InputMessageQueueRow from "./InputMessageQueueRow.svelte";
  import InputMessageSuggestions from "./InputMessageSuggestions.svelte";
  import { createExiting } from "./list.svelte";
  import { textValue } from "./text-value.svelte";

  const NO_FILES: File[] = [];
  const NO_QUEUE: QueuedMessage[] = [];
  const QUEUE_LIST = { items: '[data-part="queue-row"]' };

  let {
    size,
    value = $bindable(),
    defaultValue = "",
    onValueChange,
    onSend,
    placeholder,
    label = "Message",
    leftSlot,
    rightSlot,
    disabled = false,
    minRows = 1,
    maxRows = 8,
    clickToFocus = true,
    sendLabel,
    files = $bindable(),
    defaultFiles,
    onFilesChange,
    accept,
    maxFiles,
    filePreviewSize = 80,
    status,
    onStop,
    queue = $bindable(),
    defaultQueue,
    onQueueChange,
    showQueue = true,
    history,
    placeholderSuggestion,
    suggestions,
    class: className,
    "aria-describedby": describedBy,
    ref = $bindable(),
    ...rest
  }: InputMessageProps = $props();

  // 输入框是第 2 层表面,插槽里的弹层在它之上抬高。
  surfaceContext.set(() => 2);

  const draft = controllable(
    () => value,
    (next) => (value = next),
    () => defaultValue,
    (next) => onValueChange?.(next),
  );
  const attached = controllable(
    () => files,
    (next) => (files = next),
    () => defaultFiles ?? NO_FILES,
    (next) => onFilesChange?.(next),
  );
  const waiting = controllable(
    () => queue,
    (next) => (queue = next),
    () => defaultQueue ?? NO_QUEUE,
    (next) => onQueueChange?.(next),
  );
  let dragging = $state(false);
  // `files` / `queue` 有值也算启用,`bind:files` 与 `bind:queue` 可以单独用。
  const attachable = $derived(onFilesChange !== undefined || defaultFiles !== undefined || files !== undefined);
  const queueable = $derived(
    status !== undefined && (onQueueChange !== undefined || defaultQueue !== undefined || queue !== undefined),
  );
  const uid = $props.id();
  const ghostId = `zx-${uid}-ghost`;
  // 只用于首次渲染(服务端渲染出内容),之后由 `textValue` 写。
  const initial = untrack(() => draft.current);
  const field = textValue(
    () => draft.current,
    (next) => (draft.current = next),
  );

  const queued = createExiting(
    () => waiting.current,
    (item) => item.id,
  );
  /** 退场中的行沿用下一行的下标。 */
  const rows = $derived.by(() => {
    let index = 0;
    return queued.entries.map((entry) => ({ entry, index: entry.exiting ? index : index++ }));
  });

  const composer = behavior(inputMessageBehavior, () => {
    // 删掉的队列行退场后 DOM 才少一行,这时也要 update。
    void queued.entries;
    return {
      value: draft.current,
      onValueChange: (next) => (draft.current = next),
      files: attached.current,
      onFilesChange: attachable ? (next) => (attached.current = next) : undefined,
      queue: waiting.current,
      onQueueChange: queueable ? (next) => (waiting.current = next) : undefined,
      status,
      onSend,
      onStop,
      onDraggingChange: (next) => (dragging = next),
      disabled,
      minRows,
      maxRows,
      clickToFocus,
      accept,
      maxFiles,
      history,
      suggestions,
      placeholderSuggestion,
    };
  });
  const queueRegion = behavior(layout.regionBehavior, () => ({ open: waiting.current.length > 0 }));
  const queueList = behavior(layout.behavior, () => QUEUE_LIST);
  const swapping = behavior(swap.behavior, () => ({}));

  const send = $derived(
    inputMessageSend({
      status,
      value: draft.current,
      fileCount: attached.current.length,
      disabled,
      queueable,
      stoppable: onStop !== undefined,
      sendLabel,
    }),
  );
  const ghost = $derived(Boolean(placeholderSuggestion) && draft.current === "" && !dragging);
  const stopping = $derived(send.mode === "stop");
  const attrs = $derived(inputMessageAttrs({ size, disabled, clickToFocus }));
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach composer}>
  {#if queueable && showQueue}
    <div data-part="queue" {@attach queueRegion}>
      <div data-part="region-content">
        <div data-part="queue-list" data-zx-layout="" {@attach queueList}>
          {#each rows as { entry, index } (entry.key)}
            <InputMessageQueueRow {entry} {index} count={waiting.current.length} onExited={queued.remove} />
          {/each}
        </div>
      </div>
    </div>
  {/if}
  {#if attachable}<InputMessageAttachments files={attached.current} size={filePreviewSize} />{/if}
  <div data-part="field">
    <textarea
      data-part="textarea"
      dir="auto"
      rows={minRows}
      aria-label={label}
      aria-describedby={cx(describedBy ?? undefined, ghost && ghostId) || undefined}
      placeholder={inputMessagePlaceholder({ dragging, ghost, placeholder })}
      value={initial}
      {disabled}
      {@attach field}
    ></textarea>
    {#if ghost}
      <div data-part="ghost" aria-hidden="true">
        <div data-part="ghost-line">
          <span data-part="ghost-text">{placeholderSuggestion}</span>
          <kbd data-part="ghost-key">Tab</kbd>
        </div>
      </div>
      <span data-part="sr" id={ghostId}>Suggested prompt: {placeholderSuggestion}. Press Tab to fill it in.</span>
    {/if}
  </div>
  <div data-part="footer">
    <div data-part="left">{@render leftSlot?.()}</div>
    <div data-part="right">
      {@render rightSlot?.()}
      <button type="button" data-part="send" data-mode={send.mode} aria-label={send.label} disabled={send.disabled}>
        <span class="zx-swap" data-part="send-icon" {@attach swapping}>
          <span data-part="swap-item" data-active={stopping ? undefined : ""}>
            <Icon glyph={arrowUp} />
          </span>
          <span data-part="swap-item" data-active={stopping ? "" : undefined}>
            <span data-part="stop"></span>
          </span>
        </span>
      </button>
    </div>
  </div>
  {#if suggestions && suggestions.length > 0}
    <InputMessageSuggestions items={suggestions} open={draft.current === ""} />
  {/if}
  {#if attachable}<input type="file" data-part="file-input" tabindex="-1" hidden />{/if}
  <span data-part="sr" role="status" aria-live="polite"></span>
</div>
