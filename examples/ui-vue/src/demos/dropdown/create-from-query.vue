<script setup lang="ts">
import {
  Button,
  canCreate,
  createItemLabel,
  DropdownContent,
  DropdownMenu,
  DropdownSearch,
  DropdownTrigger,
  filterByQuery,
  MenuItem,
} from "@zerx-ui/vue";
import { computed, ref } from "vue";

const tags = ref(["Design", "Engineering", "Marketing", "Research", "Sales"]);
const picked = ref(new Set(["Design"]));
const query = ref("");
const matches = computed(() => filterByQuery(tags.value, query.value, (tag) => tag));

function toggle(tag: string) {
  if (!picked.value.delete(tag)) picked.value.add(tag);
}

function create() {
  const tag = query.value.trim();
  tags.value.push(tag);
  picked.value.add(tag);
  query.value = "";
}
</script>

<template>
  <div style="display: flex; justify-content: center; align-items: flex-start; height: 508px">
    <DropdownMenu>
      <DropdownTrigger>
        <Button variant="secondary">Tags ({{ picked.size }})</Button>
      </DropdownTrigger>
      <DropdownContent multiple>
        <DropdownSearch v-model:value="query" placeholder="Find or create…" />
        <MenuItem v-for="tag in matches" :key="tag" :value="tag" :label="tag" :checked="picked.has(tag)" @select="toggle(tag)" />
        <MenuItem
          v-if="canCreate(query, tags)"
          value="create"
          :label="createItemLabel(query)"
          :close-on-click="false"
          @select="create"
        >
          <template #icon>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
              <path d="M12 5v14M5 12h14" />
            </svg>
          </template>
        </MenuItem>
      </DropdownContent>
    </DropdownMenu>
  </div>
</template>
