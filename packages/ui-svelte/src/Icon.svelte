<script lang="ts">
  import type { Glyph } from "@zerx-ui/core/glyphs";
  import type { SVGAttributes } from "svelte/elements";

  let { glyph, strokeWidth = 1.5, ...rest }: SVGAttributes<SVGSVGElement> & { glyph: Glyph; strokeWidth?: number } =
    $props();
</script>

<svg
  width="16"
  height="16"
  {...rest}
  viewBox={glyph.viewBox}
  fill="none"
  stroke="currentColor"
  stroke-width={strokeWidth}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  {#each glyph.paths as d}<path {d} />{/each}
</svg>
