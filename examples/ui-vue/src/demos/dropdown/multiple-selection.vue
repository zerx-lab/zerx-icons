<script setup lang="ts">
import { Button, DropdownContent, DropdownMenu, DropdownTrigger, MenuItem } from "@zerx-ui/vue";
import { ref } from "vue";

const columns = ["Name", "Status", "Owner", "Priority", "Updated"];
const shown = ref(new Set(["Name", "Status"]));

function toggle(column: string) {
  if (!shown.value.delete(column)) shown.value.add(column);
}
</script>

<template>
  <div style="display: flex; justify-content: center; align-items: flex-start; height: 308px">
    <DropdownMenu>
      <DropdownTrigger>
        <Button variant="secondary">Columns</Button>
      </DropdownTrigger>
      <DropdownContent multiple>
        <MenuItem
          v-for="column in columns"
          :key="column"
          :value="column"
          :label="column"
          :checked="shown.has(column)"
          @select="toggle(column)"
        />
      </DropdownContent>
    </DropdownMenu>
  </div>
</template>
