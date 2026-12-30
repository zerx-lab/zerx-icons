<script lang="ts">
  import {
    messageScrollerAttrs,
    messageScrollerBehavior,
    messageScrollerViewportAttrs,
    type MessageScrollerBehavior,
  } from "@zerx-ui/core/message-scroller";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/message-scroller.css";
  import { behavior } from "./adapter.svelte";
  import { messageScrollerContext } from "./context";
  import type { MessageScrollerProps } from "./message-scroller";

  let {
    autoScroll,
    peek,
    label,
    onAtEndChange,
    class: className,
    children,
    ref = $bindable(),
    ...rest
  }: MessageScrollerProps = $props();

  let atEnd = $state(true);
  let handle: MessageScrollerBehavior | null = null;
  messageScrollerContext.set({
    get atEnd() {
      return atEnd;
    },
  });
  const scrolling = behavior(
    messageScrollerBehavior,
    () => ({
      autoScroll,
      peek,
      onAtEndChange: (next) => {
        atEnd = next;
        onAtEndChange?.(next);
      },
    }),
    { onHandle: (next) => (handle = next) },
  );
  const attrs = messageScrollerAttrs();

  export function scrollToEnd(): void {
    handle?.scrollToEnd();
  }
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach scrolling}>
  <div {...messageScrollerViewportAttrs({ label })}>
    {@render children?.()}
    <div data-part="spacer" aria-hidden="true"></div>
  </div>
</div>
