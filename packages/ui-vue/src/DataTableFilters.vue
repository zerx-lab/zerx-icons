<script setup lang="ts">
import "@zerx-ui/core/styles/data-table.css";
import { filter as filterGlyph } from "@zerx-ui/core/glyphs";
import { computed, shallowRef } from "vue";
import Button from "./Button.vue";
import { addableColumns, dataTablePartProps } from "./data-table.props.ts";
import DataTableColumnPicker from "./DataTableColumnPicker.vue";
import DropdownMenu from "./DropdownMenu.vue";
import DropdownTrigger from "./DropdownTrigger.vue";
import Icon from "./Icon.vue";
import Tooltip from "./Tooltip.vue";

const props = defineProps(dataTablePartProps);

const count = computed(() => props.table.columnFilters.length);
// 有 chip 行时这个按钮只管显示、隐藏它。
const toggling = computed(() => count.value > 0 && props.table.wiring.chipRows > 0);
const hidden = computed(() => props.table.filtersHidden);
const open = shallowRef(false);
</script>

<template>
  <Tooltip v-if="toggling" :content="hidden ? `Show ${count} ${count === 1 ? 'filter' : 'filters'}` : 'Hide filters'">
    <Button
      class="zx-data-table-filter-button"
      :data-zx-size="props.size"
      variant="ghost"
      size="icon"
      :active="!hidden"
      aria-label="Filters"
      :aria-pressed="!hidden"
      @click="props.table.setFiltersHidden(!hidden)"
    >
      <Icon :glyph="filterGlyph" />
      <span v-if="hidden" data-part="dot"></span>
    </Button>
  </Tooltip>
  <DropdownMenu v-else :open="open" :size="props.size" @open-change="open = $event">
    <Tooltip content="Filter" :open="open ? false : undefined">
      <DropdownTrigger>
        <Button
          :data-zx-size="props.size"
          variant="ghost"
          size="icon"
          aria-label="Filter"
          :disabled="addableColumns(props.table).length === 0"
        >
          <Icon :glyph="filterGlyph" />
        </Button>
      </DropdownTrigger>
    </Tooltip>
    <DataTableColumnPicker :table="props.table" align="end" />
  </DropdownMenu>
</template>
