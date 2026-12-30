<script lang="ts">
  import { messageScrollerContentAttrs, messageScrollerContentBehavior } from "@zerx-ui/core/message-scroller";
  import { behavior } from "./adapter.svelte";
  import type { MessageScrollerContentProps } from "./message-scroller";

  let { busy, children, ref = $bindable(), ...rest }: MessageScrollerContentProps = $props();

  const settling = behavior(messageScrollerContentBehavior, () => ({}));
</script>

<div bind:this={ref} {...rest} {...messageScrollerContentAttrs({ busy })} {@attach settling}>{@render children?.()}</div>
