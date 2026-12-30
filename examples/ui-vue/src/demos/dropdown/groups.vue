<script setup lang="ts">
import { Dropdown, DropdownLabel, DropdownSeparator, MenuItem } from "@zerx-ui/vue";
import { ref } from "vue";

const sorts = ["Name", "Date modified", "Size"];
const sort = ref("Name");
</script>

<template>
  <Dropdown aria-label="File options">
    <DropdownLabel>Sort by</DropdownLabel>
    <MenuItem v-for="label in sorts" :key="label" :value="label" :label="label" :checked="sort === label" @select="sort = label" />
    <DropdownSeparator />
    <DropdownLabel>Actions</DropdownLabel>
    <MenuItem value="rename" label="Rename" />
    <MenuItem value="duplicate" label="Duplicate" shortcut="mod+d" />
    <MenuItem value="delete" label="Delete" destructive />
  </Dropdown>
</template>
