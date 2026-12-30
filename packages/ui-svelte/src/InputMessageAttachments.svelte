<script lang="ts">
  import { inputMessageFileKey } from "@zerx-ui/core/input-message";
  import * as layout from "@zerx-ui/core/primitives/layout";
  import { behavior } from "./adapter.svelte";
  import InputMessageFile from "./InputMessageFile.svelte";
  import { createExiting } from "./list.svelte";
  import TooltipGroup from "./TooltipGroup.svelte";

  const FILE_LIST = { items: '[data-part="file"]' };

  let { files, size }: { files: File[]; size: number } = $props();

  const attached = createExiting(() => files, inputMessageFileKey);
  const region = behavior(layout.regionBehavior, () => ({ open: files.length > 0 }));
  const list = behavior(layout.behavior, () => FILE_LIST);
</script>

<div data-part="attachments" {@attach region}>
  <div data-part="region-content">
    <TooltipGroup>
      <div data-part="file-list" data-zx-layout="" {@attach list}>
        {#each attached.entries as entry (entry.key)}
          <InputMessageFile {entry} {size} onExited={attached.remove} />
        {/each}
      </div>
    </TooltipGroup>
  </div>
</div>
