<script setup lang="ts">
import type { PropType } from "vue";
import DropdownContent from "./DropdownContent.vue";
import DropdownMenu from "./DropdownMenu.vue";
import DropdownTrigger from "./DropdownTrigger.vue";
import MenuItem from "./MenuItem.vue";

const props = defineProps({
  value: { type: String, required: true },
  choices: { type: Array as PropType<readonly string[]>, required: true },
});
const emit = defineEmits<{ change: [op: string] }>();

const capital = (word: string) => word.charAt(0).toUpperCase() + word.slice(1);
</script>

<template>
  <DropdownMenu>
    <DropdownTrigger>
      <button type="button" data-part="word">{{ props.value }}</button>
    </DropdownTrigger>
    <DropdownContent :width="144" align="start">
      <MenuItem
        v-for="choice in props.choices"
        :key="choice"
        :value="choice"
        :label="capital(choice)"
        :checked="choice === props.value"
        @select="emit('change', choice)"
      />
    </DropdownContent>
  </DropdownMenu>
</template>
