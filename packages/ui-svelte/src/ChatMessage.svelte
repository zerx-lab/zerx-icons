<script lang="ts">
  import { chatMessageAttrs, chatMessageBehavior, chatMessageHasMeta } from "@zerx-ui/core/chat-message";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/chat-message.css";
  import { behavior } from "./adapter.svelte";
  import type { ChatMessageProps } from "./chat-message";
  import FileThumbnail from "./FileThumbnail.svelte";

  let {
    from,
    children,
    files,
    thumbnailSize = 64,
    time,
    actions,
    animateEntrance,
    size,
    class: className,
    ref = $bindable(),
    ...rest
  }: ChatMessageProps = $props();

  const attrs = $derived(chatMessageAttrs({ from, size }));
  const timed = $derived(from === "user" && Boolean(time));
  const entrance = behavior(chatMessageBehavior, () => ({ animateEntrance }));
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach entrance}>
  {#if files && files.length > 0}
    <div data-part="attachments">
      {#each files as file, index (index)}
        <FileThumbnail {file} size={thumbnailSize} />
      {/each}
    </div>
  {/if}
  {#if children}<div data-part="body" dir="auto">{@render children()}</div>{/if}
  {#if chatMessageHasMeta({ from, time: timed, actions: Boolean(actions) })}
    <div data-part="meta">
      {#if timed}
        <span data-part="time">{#if typeof time === "string"}{time}{:else}{@render time?.()}{/if}</span>
      {/if}
      {#if actions}<div data-part="actions">{@render actions()}</div>{/if}
    </div>
  {/if}
</div>
