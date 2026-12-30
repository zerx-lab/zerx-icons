<script lang="ts">
  import { comboboxListAttrs } from "@zerx-ui/core/combobox";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/autocomplete.css";
  import type { AutocompleteListProps } from "./autocomplete";
  import AutocompleteItem from "./AutocompleteItem.svelte";
  import { autocompleteContext } from "./context";
  import { heldWhileClosed } from "./menu.svelte";

  let { renderItem, ref = $bindable(), ...rest }: AutocompleteListProps = $props();

  const autocomplete = autocompleteContext.require("AutocompleteList");
  const rows = heldWhileClosed(
    () => autocomplete.rows.rows,
    () => autocomplete.shown,
  );
</script>

<div bind:this={ref} {...rest} {...comboboxListAttrs(autocomplete.id)}>
  {#each rows.current as item (item.value)}
    {#if renderItem}
      {@render renderItem(item)}
    {:else}
      <AutocompleteItem value={item.value} icon={item.icon} disabled={item.disabled ?? false} />
    {/if}
  {/each}
</div>
