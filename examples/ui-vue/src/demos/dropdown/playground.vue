<script setup lang="ts">
import {
  Button,
  canCreate,
  createItemLabel,
  Dropdown,
  DropdownContent,
  DropdownEmpty,
  DropdownLabel,
  DropdownMenu,
  DropdownSearch,
  DropdownSeparator,
  DropdownSub,
  DropdownSubContent,
  DropdownSubTrigger,
  DropdownTrigger,
  filterByQuery,
  MenuItem,
} from "@zerx-ui/vue";
import { computed, ref } from "vue";

const props = withDefaults(
  defineProps<{
    mode?: "menu" | "inline";
    selection?: "single" | "multiple" | "none";
    search?: boolean;
    creatable?: boolean;
    icons?: boolean;
    groups?: boolean;
    disabledRow?: boolean;
    submenu?: boolean;
  }>(),
  { mode: "menu", selection: "single", icons: true, submenu: true },
);

const file = "M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18";
const plus = "M12 5v14M5 12h14";
const share = "M12 4v12M7 9l5-5 5 5M5 20h14";

const items = ref(["Overview", "Activity", "Members", "Settings"]);
const picked = ref(["Overview"]);
const query = ref("");
const multiple = computed(() => props.selection === "multiple");
const matches = computed(() => (props.search ? filterByQuery(items.value, query.value, (item) => item) : items.value));
const creating = computed(() => props.search && props.creatable && canCreate(query.value, items.value));

function pick(item: string) {
  if (!multiple.value) picked.value = [item];
  else if (picked.value.includes(item)) picked.value = picked.value.filter((other) => other !== item);
  else picked.value = [...picked.value, item];
}

function create() {
  const item = query.value.trim();
  items.value.push(item);
  picked.value = multiple.value ? [...picked.value, item] : [item];
  query.value = "";
}
</script>

<template>
  <div :style="props.mode === 'menu' ? 'display: flex; justify-content: center; align-items: flex-start; height: 548px' : 'display: contents'">
    <DropdownMenu>
      <DropdownTrigger v-if="props.mode === 'menu'">
        <Button variant="secondary">Open menu</Button>
      </DropdownTrigger>
      <component
        :is="props.mode === 'menu' ? DropdownContent : Dropdown"
        :key="props.mode"
        :multiple="multiple"
        :aria-label="props.mode === 'inline' ? 'Pages' : undefined"
      >
        <DropdownSearch v-if="props.search" v-model:value="query" />
        <DropdownLabel v-if="props.groups">Workspace</DropdownLabel>
        <MenuItem
          v-for="(item, index) in matches"
          :key="item"
          :value="item"
          :label="item"
          :checked="props.selection === 'none' ? undefined : picked.includes(item)"
          :disabled="props.disabledRow && index === 1"
          @select="pick(item)"
        >
          <template v-if="props.icons" #icon>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
              <path :d="file" />
            </svg>
          </template>
        </MenuItem>
        <MenuItem v-if="creating" value="create" :label="createItemLabel(query)" :close-on-click="!multiple" @select="create">
          <template #icon>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
              <path :d="plus" />
            </svg>
          </template>
        </MenuItem>
        <DropdownEmpty v-if="matches.length === 0 && !creating">No results</DropdownEmpty>
        <template v-if="props.submenu">
          <DropdownSeparator />
          <DropdownLabel v-if="props.groups">More</DropdownLabel>
          <DropdownSub>
            <DropdownSubTrigger value="share" label="Share">
              <template v-if="props.icons" #icon>
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
                  <path :d="share" />
                </svg>
              </template>
            </DropdownSubTrigger>
            <DropdownSubContent>
              <MenuItem value="link" label="Copy link" />
              <MenuItem value="email" label="Email" />
            </DropdownSubContent>
          </DropdownSub>
        </template>
      </component>
    </DropdownMenu>
  </div>
</template>
