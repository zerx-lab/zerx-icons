<script lang="ts">
  import { close } from "@zerx-ui/core/glyphs";
  import { inputMessageFileEnter } from "@zerx-ui/core/input-message";
  import * as layout from "@zerx-ui/core/primitives/layout";
  import { behavior } from "./adapter.svelte";
  import FileThumbnail from "./FileThumbnail.svelte";
  import Icon from "./Icon.svelte";
  import Tooltip from "./Tooltip.svelte";

  let { entry, size, onExited }: { entry: layout.ListEntry<File>; size: number; onExited: (key: string) => void } =
    $props();

  const entering = behavior(layout.itemBehavior, () => ({
    ...inputMessageFileEnter,
    exiting: entry.exiting,
    onExitComplete: () => onExited(entry.key),
  }));
</script>

<div data-part="file" data-key={entry.key} {@attach entering}>
  <FileThumbnail file={entry.item} {size} />
  <Tooltip content="Remove" side="top">
    {#snippet child(props)}
      <button {...props} type="button" data-part="file-remove" aria-label={`Remove ${entry.item.name}`}>
        <Icon glyph={close} strokeWidth={2} />
      </button>
    {/snippet}
  </Tooltip>
</div>
