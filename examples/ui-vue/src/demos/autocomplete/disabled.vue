<script setup lang="ts">
import { Autocomplete, AutocompleteInput } from "@zerx-ui/vue";
</script>

<template>
  <Autocomplete :items="[]" default-value="Lisbon" disabled>
    <AutocompleteInput aria-label="City" style="width: 280px" />
  </Autocomplete>
</template>
