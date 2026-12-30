<script setup lang="ts">
import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxList } from "@zerx-ui/vue";
import { ref } from "vue";

const countries = ["France", "Germany", "Japan", "Portugal", "Sweden"];
const country = ref("");
</script>

<template>
  <div style="display: flex; flex-direction: column; justify-content: flex-start; align-items: center; gap: 16px; height: 428px">
    <Combobox :items="countries" :value="country" required @value-change="country = $event as string">
      <ComboboxInput
        aria-label="Billing country"
        placeholder="Billing country…"
        :error="country ? undefined : 'Choose a country to continue.'"
        style="width: 260px"
      />
      <ComboboxContent>
        <ComboboxList />
        <ComboboxEmpty>No country found</ComboboxEmpty>
      </ComboboxContent>
    </Combobox>
    <Combobox :items="countries" default-value="Japan" disabled>
      <ComboboxInput aria-label="Shipping country" style="width: 260px" />
      <ComboboxContent>
        <ComboboxList />
      </ComboboxContent>
    </Combobox>
  </div>
</template>
