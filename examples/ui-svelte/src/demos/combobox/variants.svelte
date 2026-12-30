<script lang="ts">
  import {
    Combobox,
    ComboboxContent,
    ComboboxEmpty,
    ComboboxInput,
    ComboboxList,
    type ComboboxVariant,
  } from "@zerx-ui/svelte";

  const currencies = ["Euro", "US dollar", "Pound sterling", "Yen", "Swiss franc"];
  const variants: ComboboxVariant[] = ["bordered", "borderless"];
</script>

<div style="display: flex; flex-wrap: wrap; justify-content: center; align-items: flex-start; gap: 16px; height: 328px">
  {#each variants as variant (variant)}
    <Combobox items={currencies}>
      <ComboboxInput {variant} aria-label={`Currency, ${variant}`} placeholder="Currency…" style="width: 200px" />
      <ComboboxContent>
        <ComboboxList />
        <ComboboxEmpty>No currency found</ComboboxEmpty>
      </ComboboxContent>
    </Combobox>
  {/each}
</div>
