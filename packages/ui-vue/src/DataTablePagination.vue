<script setup lang="ts">
import "@zerx-ui/core/styles/data-table.css";
import { pageSizeChoices, rowCountText } from "@zerx-ui/core/data-table";
import { chevronLeft, chevronRight } from "@zerx-ui/core/glyphs";
import { computed } from "vue";
import Button from "./Button.vue";
import { dataTablePaginationProps } from "./data-table.props.ts";
import Icon from "./Icon.vue";
import Select from "./Select.vue";
import SelectContent from "./SelectContent.vue";
import SelectItem from "./SelectItem.vue";
import SelectTrigger from "./SelectTrigger.vue";
import Tooltip from "./Tooltip.vue";
import TooltipGroup from "./TooltipGroup.vue";

const props = defineProps(dataTablePaginationProps);
const choices = computed(() => pageSizeChoices(props.pageSizes, props.table.pageSize));
</script>

<template>
  <div class="zx-data-table-pagination" :data-zx-size="props.size">
    <div data-part="count" aria-live="polite">
      {{ rowCountText(props.table.selectedTop.length, props.table.pageNodes.length, props.table.total, props.table.pageCount) }}
    </div>
    <div data-part="controls">
      <div v-if="choices.length > 0" data-part="group">
        <span>Rows per page</span>
        <Select :value="String(props.table.pageSize)" :size="props.size" @value-change="props.table.setPageSize(Number($event))">
          <SelectTrigger variant="borderless" aria-label="Rows per page" />
          <SelectContent>
            <SelectItem v-for="choice in choices" :key="choice" :value="String(choice)" :label="String(choice)" />
          </SelectContent>
        </Select>
      </div>
      <div data-part="group">
        <span>Page {{ props.table.pageIndex + 1 }} of {{ props.table.pageCount }}</span>
        <TooltipGroup>
          <Tooltip content="Previous page">
            <Button
              data-part="nav"
              variant="ghost"
              size="icon"
              aria-label="Previous page"
              :disabled="props.table.pageIndex <= 0"
              @click="props.table.setPageIndex(props.table.pageIndex - 1)"
            >
              <Icon :glyph="chevronLeft" />
            </Button>
          </Tooltip>
          <Tooltip content="Next page">
            <Button
              data-part="nav"
              variant="ghost"
              size="icon"
              aria-label="Next page"
              :disabled="props.table.pageIndex >= props.table.pageCount - 1"
              @click="props.table.setPageIndex(props.table.pageIndex + 1)"
            >
              <Icon :glyph="chevronRight" />
            </Button>
          </Tooltip>
        </TooltipGroup>
      </div>
    </div>
  </div>
</template>
