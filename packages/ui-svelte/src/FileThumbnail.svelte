<script lang="ts">
  import {
    fileThumbnailAttrs,
    fileThumbnailBehavior,
    fileThumbnailKind,
    fileThumbnailName,
    fileThumbnailStyle,
  } from "@zerx-ui/core/file-thumbnail";
  import { file as fileGlyph } from "@zerx-ui/core/glyphs";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/file-thumbnail.css";
  import { behavior } from "./adapter.svelte";
  import type { FileThumbnailProps } from "./file-thumbnail";
  import Icon from "./Icon.svelte";

  let { file, size, radius, class: className, style, ref = $bindable(), ...rest }: FileThumbnailProps = $props();

  const attrs = $derived(fileThumbnailAttrs({ file }));
  const name = $derived(fileThumbnailName(file));
  const css = $derived(
    [...Object.entries(fileThumbnailStyle({ size, radius })).map(([key, value]) => `${key}: ${value}`), style]
      .filter(Boolean)
      .join("; ") || undefined,
  );
  const loading = behavior(fileThumbnailBehavior, () => ({ file }));
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} style={css} {@attach loading}>
  {#if fileThumbnailKind(file) === "image"}
    <img data-part="image" alt={name} draggable="false" />
    <span data-part="spinner" role="status" aria-label="Loading preview"></span>
  {/if}
  <span data-part="fallback" role="img" aria-label={name}><Icon glyph={fileGlyph} /></span>
</div>
