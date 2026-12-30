<script lang="ts">
  import { arrowDown, cornerDownLeft } from "@zerx-ui/core/glyphs";
  import * as layout from "@zerx-ui/core/primitives/layout";
  import { behavior } from "./adapter.svelte";
  import Icon from "./Icon.svelte";

  let { items, open }: { items: readonly string[]; open: boolean } = $props();

  const id = $props.id();
  const region = behavior(layout.regionBehavior, () => ({ open, fade: false }));
</script>

<div data-part="suggestions" {@attach region}>
  <div data-part="region-content">
    <div data-part="listbox" role="listbox" aria-label="Suggested prompts">
      <div data-part="highlight" aria-hidden="true"></div>
      {#each items as text, index (text)}
        <div id={`zx-${id}-${index}`} data-part="option" role="option" aria-selected="false" data-zx-item="">
          <span data-part="option-text">{text}</span>
          <span data-part="hint" aria-hidden="true">
            <Icon glyph={cornerDownLeft} data-part="hint-enter" />
            <Icon glyph={arrowDown} data-part="hint-down" />
          </span>
        </div>
      {/each}
    </div>
  </div>
</div>
