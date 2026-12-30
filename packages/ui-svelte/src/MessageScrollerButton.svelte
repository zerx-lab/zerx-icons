<script lang="ts">
  import { arrowDown } from "@zerx-ui/core/glyphs";
  import { messageScrollerButtonAttrs, messageScrollerButtonEnter } from "@zerx-ui/core/message-scroller";
  import * as layout from "@zerx-ui/core/primitives/layout";
  import { behavior, createHeld } from "./adapter.svelte";
  import { messageScrollerContext } from "./context";
  import Icon from "./Icon.svelte";
  import type { MessageScrollerButtonProps } from "./message-scroller";

  let { label }: MessageScrollerButtonProps = $props();

  const scroller = messageScrollerContext.get();
  const atEnd = $derived(scroller?.atEnd ?? true);
  const held = createHeld(() => !atEnd);
  const entering = behavior(layout.itemBehavior, () => ({
    ...messageScrollerButtonEnter,
    exiting: atEnd,
    onExitComplete: held.release,
  }));
</script>

{#if held.mounted}
  <button {...messageScrollerButtonAttrs({ label })} {@attach entering}><Icon glyph={arrowDown} /></button>
{/if}
