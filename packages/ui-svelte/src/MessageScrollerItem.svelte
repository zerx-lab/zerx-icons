<script lang="ts">
  import { messageScrollerItemAttrs } from "@zerx-ui/core/message-scroller";
  import type { MessageScrollerItemProps } from "./message-scroller";

  let { anchor, children, ref = $bindable(), ...rest }: MessageScrollerItemProps = $props();
</script>

<div bind:this={ref} {...rest} {...messageScrollerItemAttrs({ anchor })}>{@render children?.()}</div>
