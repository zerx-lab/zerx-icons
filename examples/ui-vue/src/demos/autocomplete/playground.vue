<script setup lang="ts">
import {
  Autocomplete,
  AutocompleteContent,
  AutocompleteEmpty,
  AutocompleteInput,
  AutocompleteList,
  AutocompleteStatus,
} from "@zerx-ui/vue";

const props = withDefaults(
  defineProps<{
    icon?: boolean;
    clearable?: boolean;
    inlineComplete?: boolean;
    loading?: boolean;
    error?: boolean;
    disabled?: boolean;
  }>(),
  { icon: true, inlineComplete: true },
);

const cities = ["Amsterdam", "Barcelona", "Berlin", "Copenhagen", "Lisbon", "London", "Porto", "Prague", "Vienna"];
</script>

<template>
  <div style="display: flex; justify-content: center; align-items: flex-start; height: 428px">
    <Autocomplete
      :items="cities"
      :inline-complete="props.inlineComplete"
      :loading="props.loading"
      :disabled="props.disabled"
    >
      <AutocompleteInput
        aria-label="City"
        placeholder="Where to?"
        :clearable="props.clearable"
        :error="props.error"
        style="width: 280px"
      >
        <template v-if="props.icon" #icon>
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
            <path d="M12 21s-6-5.5-6-11a6 6 0 0 1 12 0c0 5.5-6 11-6 11zM12 8a2 2 0 1 1 0 4a2 2 0 1 1 0-4z" />
          </svg>
        </template>
      </AutocompleteInput>
      <AutocompleteContent>
        <AutocompleteList />
        <AutocompleteEmpty>No city found</AutocompleteEmpty>
        <AutocompleteStatus loading-label="Searching…" />
      </AutocompleteContent>
    </Autocomplete>
  </div>
</template>
