<script setup lang="ts">
import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxList } from "@zerx-ui/vue";

const currencies = ["Euro", "US dollar", "Pound sterling", "Yen", "Swiss franc"];
const variants = ["bordered", "borderless"] as const;
</script>

<template>
  <div style="display: flex; flex-wrap: wrap; justify-content: center; align-items: flex-start; gap: 16px; height: 328px">
    <Combobox v-for="variant in variants" :key="variant" :items="currencies">
      <ComboboxInput :variant="variant" :aria-label="`Currency, ${variant}`" placeholder="Currency…" style="width: 200px" />
      <ComboboxContent>
        <ComboboxList />
        <ComboboxEmpty>No currency found</ComboboxEmpty>
      </ComboboxContent>
    </Combobox>
  </div>
</template>
