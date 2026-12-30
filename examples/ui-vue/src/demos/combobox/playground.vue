<script setup lang="ts">
import {
  Combobox,
  ComboboxChips,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxInput,
  ComboboxList,
} from "@zerx-ui/vue";
import { ref } from "vue";

const props = withDefaults(
  defineProps<{
    multiple?: boolean;
    creatable?: boolean;
    hideSelected?: boolean;
    variant?: "bordered" | "borderless";
    icon?: boolean;
    clearable?: boolean;
    error?: boolean;
    disabled?: boolean;
  }>(),
  { multiple: true },
);

const items = ref(["Design", "Engineering", "Marketing", "Sales", "Support"]);
function create(query: string) {
  items.value = [...items.value, query];
  return { value: query, label: query };
}
</script>

<template>
  <div style="display: flex; justify-content: center; align-items: flex-start; height: 428px">
    <!-- 单选与多选的值形状不同,切换时重建。 -->
    <Combobox
      :key="String(props.multiple)"
      :items="items"
      :multiple="props.multiple"
      :hide-selected="props.hideSelected"
      :disabled="props.disabled"
      :on-create="props.creatable ? create : undefined"
    >
      <component
        :is="props.multiple ? ComboboxChips : ComboboxInput"
        :variant="props.variant"
        aria-label="Team"
        placeholder="Search teams…"
        :clearable="props.clearable"
        :error="props.error ? 'Choose a team to continue.' : undefined"
        style="width: 280px"
      >
        <template v-if="props.icon" #icon>
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
            <path d="M10.5 4a6.5 6.5 0 1 1 0 13a6.5 6.5 0 1 1 0-13zM15.2 15.2L20 20" />
          </svg>
        </template>
      </component>
      <ComboboxContent>
        <ComboboxList />
        <ComboboxEmpty all-selected="Every team is added">No team found</ComboboxEmpty>
      </ComboboxContent>
    </Combobox>
  </div>
</template>
