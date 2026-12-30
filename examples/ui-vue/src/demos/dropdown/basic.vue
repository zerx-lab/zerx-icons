<script setup lang="ts">
import { Dropdown, MenuItem } from "@zerx-ui/vue";
import { ref } from "vue";

const views = [
  ["list", "List", "M9 6h11M9 12h11M9 18h11M4 6h.01M4 12h.01M4 18h.01"],
  ["board", "Board", "M5 4h4v16H5zM15 4h4v10h-4z"],
  ["calendar", "Calendar", "M4 6h16v14H4zM4 10h16M8 3v4M16 3v4"],
  ["gallery", "Gallery", "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z"],
] as const;
const view = ref<string>("list");
</script>

<template>
  <Dropdown aria-label="View">
    <MenuItem
      v-for="[value, label, path] in views"
      :key="value"
      :value="value"
      :label="label"
      :checked="view === value"
      @select="view = value"
    >
      <template #icon>
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
          <path :d="path" />
        </svg>
      </template>
    </MenuItem>
  </Dropdown>
</template>
