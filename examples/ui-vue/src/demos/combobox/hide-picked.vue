<script setup lang="ts">
import { Combobox, ComboboxChips, ComboboxContent, ComboboxEmpty, ComboboxList } from "@zerx-ui/vue";

const teammates = ["Ada Okafor", "Ben Ruiz", "Chloe Martin", "Dmitri Novak", "Emi Tanaka"];
</script>

<template>
  <div style="display: flex; justify-content: center; align-items: flex-start; height: 408px">
    <Combobox :items="teammates" multiple hide-selected :default-value="['Ada Okafor']">
      <ComboboxChips aria-label="Reviewers" placeholder="Add a reviewer…" style="width: 320px" />
      <ComboboxContent>
        <ComboboxList />
        <ComboboxEmpty all-selected="Everyone is added">No teammate found</ComboboxEmpty>
      </ComboboxContent>
    </Combobox>
  </div>
</template>
