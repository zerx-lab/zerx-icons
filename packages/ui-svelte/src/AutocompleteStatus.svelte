<script lang="ts">
  import { autocompleteStatusAttrs } from "@zerx-ui/core/autocomplete";
  import { spinner } from "@zerx-ui/core/glyphs";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/autocomplete.css";
  import type { AutocompleteStatusProps } from "./autocomplete";
  import { autocompleteContext } from "./context";
  import Icon from "./Icon.svelte";
  import { heldWhileClosed } from "./menu.svelte";

  let {
    loadingLabel,
    moreLabel = (hiddenCount: number) => `${hiddenCount} more`,
    children,
    ref = $bindable(),
    ...rest
  }: AutocompleteStatusProps = $props();

  const autocomplete = autocompleteContext.require("AutocompleteStatus");
  const hidden = heldWhileClosed(
    () => autocomplete.rows.hidden,
    () => autocomplete.shown,
  );
</script>

<div bind:this={ref} {...rest} {...autocompleteStatusAttrs()}>{#if children}{@render children()}{:else if autocomplete.loading && loadingLabel}<span data-part="spinner"><Icon glyph={spinner} /></span>{#if typeof loadingLabel === "string"}{loadingLabel}{:else}{@render loadingLabel()}{/if}{:else if hidden.current > 0}{moreLabel(hidden.current)}{/if}</div>
