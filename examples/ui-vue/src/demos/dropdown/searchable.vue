<script setup lang="ts">
import {
  Button,
  DropdownContent,
  DropdownEmpty,
  DropdownMenu,
  DropdownSearch,
  DropdownTrigger,
  filterByQuery,
  MenuItem,
} from "@zerx-ui/vue";
import { computed, ref } from "vue";

const countries = [
  "Argentina",
  "Australia",
  "Brazil",
  "Canada",
  "Chile",
  "Denmark",
  "Egypt",
  "Finland",
  "France",
  "Germany",
  "India",
  "Italy",
  "Japan",
  "Kenya",
  "Mexico",
  "Norway",
  "Portugal",
  "Spain",
];
const country = ref("Japan");
const query = ref("");
const matches = computed(() => filterByQuery(countries, query.value, (name) => name));
</script>

<template>
  <div style="display: flex; justify-content: center; align-items: flex-start; height: 548px">
    <DropdownMenu>
      <DropdownTrigger>
        <Button variant="secondary">{{ country }}</Button>
      </DropdownTrigger>
      <DropdownContent>
        <DropdownSearch v-model:value="query" />
        <MenuItem
          v-for="name in matches"
          :key="name"
          :value="name"
          :label="name"
          :checked="country === name"
          @select="country = name"
        />
        <DropdownEmpty v-if="matches.length === 0">No countries found</DropdownEmpty>
      </DropdownContent>
    </DropdownMenu>
  </div>
</template>
