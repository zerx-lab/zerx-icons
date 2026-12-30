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

const labels = ["Accessibility", "Bug", "Design", "Documentation", "Enhancement", "Performance", "Question", "Security"];
const picked = ref(new Set(["Bug"]));
const query = ref("");
const matches = computed(() => filterByQuery(labels, query.value, (label) => label));

function toggle(label: string) {
  if (!picked.value.delete(label)) picked.value.add(label);
}
</script>

<template>
  <div style="display: flex; justify-content: center; align-items: flex-start; height: 448px">
    <DropdownMenu>
      <DropdownTrigger>
        <Button variant="secondary">Labels ({{ picked.size }})</Button>
      </DropdownTrigger>
      <DropdownContent multiple>
        <DropdownSearch v-model:value="query" placeholder="Search labels…" />
        <MenuItem
          v-for="label in matches"
          :key="label"
          :value="label"
          :label="label"
          :checked="picked.has(label)"
          @select="toggle(label)"
        />
        <DropdownEmpty v-if="matches.length === 0">No labels found</DropdownEmpty>
      </DropdownContent>
    </DropdownMenu>
  </div>
</template>
