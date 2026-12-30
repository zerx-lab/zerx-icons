<script setup lang="ts">
import {
  Autocomplete,
  AutocompleteContent,
  AutocompleteEmpty,
  AutocompleteInput,
  AutocompleteList,
  AutocompleteStatus,
} from "@zerx-ui/vue";

const ingredients = [
  "Basil",
  "Bay leaf",
  "Black pepper",
  "Cardamom",
  "Cinnamon",
  "Clove",
  "Coriander",
  "Cumin",
  "Dill",
  "Fennel",
  "Ginger",
  "Nutmeg",
  "Oregano",
  "Paprika",
  "Rosemary",
  "Thyme",
];
</script>

<template>
  <div style="display: flex; justify-content: center; align-items: flex-start; height: 328px">
    <Autocomplete :items="ingredients" :limit="5">
      <AutocompleteInput aria-label="Ingredient" placeholder="Add an ingredient…" style="width: 280px" />
      <AutocompleteContent>
        <AutocompleteList />
        <AutocompleteEmpty>No ingredient found</AutocompleteEmpty>
        <AutocompleteStatus />
      </AutocompleteContent>
    </Autocomplete>
  </div>
</template>
