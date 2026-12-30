<script setup lang="ts">
import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxList } from "@zerx-ui/vue";

const frameworks = ["Next.js", "SvelteKit", "Nuxt", "Remix", "Astro", "SolidStart", "Qwik City", "TanStack Start"];
</script>

<template>
  <div style="display: flex; justify-content: center; align-items: flex-start; height: 328px">
    <Combobox :items="frameworks">
      <ComboboxInput aria-label="Framework" placeholder="Search frameworks…" style="width: 240px" />
      <ComboboxContent>
        <ComboboxList />
        <ComboboxEmpty>No framework found</ComboboxEmpty>
      </ComboboxContent>
    </Combobox>
  </div>
</template>
