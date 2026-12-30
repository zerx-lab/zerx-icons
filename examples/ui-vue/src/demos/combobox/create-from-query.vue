<script setup lang="ts">
import { Combobox, ComboboxChips, ComboboxContent, ComboboxEmpty, ComboboxList } from "@zerx-ui/vue";
import { ref } from "vue";

const labels = ref(["Bug", "Feature", "Design", "Docs"]);

function create(query: string) {
  labels.value = [...labels.value, query];
  return { value: query, label: query };
}
</script>

<template>
  <div style="display: flex; justify-content: center; align-items: flex-start; height: 408px">
    <Combobox :items="labels" multiple :default-value="['Bug']" :on-create="create">
      <ComboboxChips aria-label="Labels" placeholder="Add a label…" style="width: 320px" />
      <ComboboxContent>
        <ComboboxList />
        <ComboboxEmpty>No label found</ComboboxEmpty>
      </ComboboxContent>
    </Combobox>
  </div>
</template>
