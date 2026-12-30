<script lang="ts">
  import { breadcrumbSeparatorAttrs } from "@zerx-ui/core/breadcrumb";
  import { chevronRight } from "@zerx-ui/core/glyphs";
  import type { Snippet } from "svelte";
  import { breadcrumbContext } from "./context";
  import Icon from "./Icon.svelte";

  let { icon, children }: { icon: Snippet | undefined; children: Snippet | undefined } = $props();

  const breadcrumb = breadcrumbContext.get();
  const separator = $derived(breadcrumb?.separator);
</script>

{@render icon?.()}{#if children}<span data-part="label">{@render children()}</span>{/if}{#if separator !== null}<span
    {...breadcrumbSeparatorAttrs({ chevron: separator === undefined })}
    >{#if separator === undefined}<Icon glyph={chevronRight} />{:else if typeof separator === "string"}{separator}{:else}{@render separator()}{/if}</span
  >{/if}
