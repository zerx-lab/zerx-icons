<script setup lang="ts">
/** 有行操作时给行套右键菜单;没有时原样渲染。 */
import type { PropType } from "vue";
import ContextMenu from "./ContextMenu.vue";
import ContextMenuContent from "./ContextMenuContent.vue";
import ContextMenuTrigger from "./ContextMenuTrigger.vue";
import type { DataTableRowAction } from "./data-table-state.ts";
import MenuItem from "./MenuItem.vue";

const props = defineProps({
  items: Array as PropType<DataTableRowAction[]>,
});
const emit = defineEmits<{ openChange: [open: boolean] }>();
defineSlots<{ default?(): unknown }>();
</script>

<template>
  <ContextMenu v-if="props.items" @open-change="emit('openChange', $event)">
    <ContextMenuTrigger as-child>
      <slot />
    </ContextMenuTrigger>
    <ContextMenuContent :width="224">
      <MenuItem
        v-for="action in props.items"
        :key="action.label"
        :value="action.label"
        :label="action.label"
        :destructive="action.destructive"
        :disabled="action.disabled"
        @select="action.onSelect"
      >
        <template v-if="action.icon" #icon><component :is="action.icon" /></template>
      </MenuItem>
    </ContextMenuContent>
  </ContextMenu>
  <slot v-else />
</template>
