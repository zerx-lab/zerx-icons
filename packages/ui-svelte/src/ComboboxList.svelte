<script lang="ts">
  import { comboboxListAttrs } from "@zerx-ui/core/combobox";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/combobox.css";
  import type { ComboboxListProps } from "./combobox";
  import ComboboxCreate from "./ComboboxCreate.svelte";
  import ComboboxItem from "./ComboboxItem.svelte";
  import { comboboxContext, comboboxRowsContext } from "./context";

  let { renderItem, ref = $bindable(), ...rest }: ComboboxListProps = $props();

  const combobox = comboboxContext.require("ComboboxList");
  const rows = comboboxRowsContext.require("ComboboxList");
</script>

<div bind:this={ref} {...rest} {...comboboxListAttrs(combobox.id, combobox.multiple)}>
  {#each rows.current.rows as item (item.value)}
    {#if renderItem}
      {@render renderItem(item)}
    {:else}
      <ComboboxItem value={item.value} icon={item.icon} disabled={item.disabled ?? false} />
    {/if}
  {/each}
  {#if rows.current.create !== null}<ComboboxCreate query={rows.current.create} />{/if}
</div>
