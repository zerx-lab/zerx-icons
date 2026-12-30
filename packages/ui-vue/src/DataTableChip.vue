<script setup lang="ts">
import {
  chipWidthBehavior,
  columnLabel,
  dateFilterOps,
  filterOptions,
  textFilterOps,
  type DataTableFilter,
  type DataTableFilterValue,
  type DateFilterOp,
  type TextFilterOp,
} from "@zerx-ui/core/data-table";
import { addDays, addMonths, startOfMonth, todayDate } from "@zerx-ui/core/date";
import { close } from "@zerx-ui/core/glyphs";
import * as layout from "@zerx-ui/core/primitives/layout";
import { computed, onBeforeUnmount, onMounted, shallowRef, watch, type PropType } from "vue";
import { useBehavior, vFieldValue } from "./adapter.ts";
import type { CalendarValue } from "./calendar.ts";
import { badgeDot } from "./data-table.props.ts";
import type { DataTableState } from "./data-table-state.ts";
import DataTableNumberBound from "./DataTableNumberBound.vue";
import DataTableOperator from "./DataTableOperator.vue";
import DatePicker from "./DatePicker.vue";
import DropdownContent from "./DropdownContent.vue";
import DropdownMenu from "./DropdownMenu.vue";
import DropdownTrigger from "./DropdownTrigger.vue";
import Icon from "./Icon.vue";
import MenuItem from "./MenuItem.vue";
import Tooltip from "./Tooltip.vue";

const props = defineProps({
  table: { type: Object as PropType<DataTableState<unknown>>, required: true },
  filter: { type: Object as PropType<DataTableFilter>, required: true },
  exiting: Boolean,
  /** 随整行一起到来时的序号(进场错开),否则 `undefined`。 */
  arriving: Number,
});
const emit = defineEmits<{ exited: [id: string] }>();

/** chip 进场起点与退场终点。 */
const CHIP_HIDDEN = { opacity: 0, blur: 4, scale: 0.96 };
const item = useBehavior(layout.itemBehavior, () => ({
  hidden: CHIP_HIDDEN,
  tier: "moderate" as const,
  // 随整行到来的 chip 由样式按序号错开进场。
  ...(props.arriving !== undefined && { appear: false }),
  exiting: props.exiting,
  onExitComplete: () => emit("exited", props.filter.id),
}));
const chipWidth = useBehavior(chipWidthBehavior, () => undefined);
const chip = shallowRef<HTMLElement | null>(null);
function setChip(element: unknown): void {
  chip.value = element as HTMLElement | null;
  item.ref(chip.value);
  chipWidth.ref(chip.value);
}

const column = computed(() => props.table.columns.find((each) => each.id === props.filter.id));
const label = computed(() => (column.value ? columnLabel(column.value) : ""));
const value = computed(() => props.filter.value);
const update = (next: DataTableFilterValue): void => props.table.setFilter(props.filter.id, next);
const menuOpen = shallowRef(false);

// 一次请求只打开一次:文本和数字直接聚焦,选项菜单等 chip 落定后打开,日期不自动弹。
const requested = computed(() => props.table.wiring.requestedFilter === props.filter.id);
let timer = 0;
function answer(): void {
  window.clearTimeout(timer);
  if (!requested.value) return;
  const kind = value.value.kind;
  timer = window.setTimeout(
    () => {
      if (kind === "options") menuOpen.value = true;
      else if (kind !== "date") chip.value?.querySelector<HTMLInputElement>('input[data-part="input"]')?.focus();
      props.table.wiring.requestFilter(null);
    },
    // 错开进场的 chip 再加上它自己的延迟。
    kind === "options" ? 150 + (parseFloat(getComputedStyle(chip.value as HTMLElement).animationDelay) || 0) * 1000 : 0,
  );
}
onMounted(answer);
watch(requested, answer, { flush: "post" });
onBeforeUnmount(() => window.clearTimeout(timer));

/* 日期 */

const datePresets = () => {
  const today = todayDate();
  const month = startOfMonth(today);
  return [
    { label: "Today", range: { from: today, to: today } },
    { label: "Last 7 days", range: { from: addDays(today, -6), to: today } },
    { label: "Last 30 days", range: { from: addDays(today, -29), to: today } },
    { label: "This month", range: { from: month, to: today } },
    { label: "Last 3 months", range: { from: addMonths(today, -3), to: today } },
    { label: "This year", range: { from: `${today.slice(0, 4)}-01-01`, to: today } },
  ];
};
const dateValue = computed<CalendarValue>(() => {
  const filter = value.value;
  if (filter.kind !== "date") return null;
  if ((filter.op ?? "between") !== "between") return filter.from ?? null;
  return filter.from ? { from: filter.from, to: filter.to } : null;
});
function setDate(next: CalendarValue): void {
  const filter = value.value;
  if (filter.kind !== "date") return;
  if (next === null || typeof next === "string") update({ ...filter, from: next ?? undefined, to: undefined });
  else update({ ...filter, from: next.from, to: next.to });
}

/* 选项 */

const options = computed(() => (column.value ? filterOptions(column.value, props.table.data) : []));
const values = computed(() => (value.value.kind === "options" ? value.value.values : []));
const picked = computed(() => options.value.filter((option) => values.value.includes(option.value)));
const word = computed(() => {
  const many = picked.value.length > 1;
  return value.value.kind === "options" && value.value.op === "is not"
    ? many
      ? "is none of"
      : "is not"
    : many
      ? "is any of"
      : "is";
});
const capital = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);
function setOptionOp(op: "is" | "is not"): void {
  if (value.value.kind === "options") update({ ...value.value, op });
}
function toggle(option: string): void {
  if (value.value.kind !== "options") return;
  const current = value.value.values;
  update({
    ...value.value,
    values: current.includes(option) ? current.filter((each) => each !== option) : [...current, option],
  });
}
</script>

<template>
  <div
    v-if="column"
    :ref="setChip"
    class="zx-data-table-chip"
    role="group"
    :aria-label="`${label} filter`"
    :data-exiting="props.exiting ? '' : undefined"
    :data-arriving="props.arriving === undefined ? undefined : ''"
    :style="props.arriving === undefined ? undefined : { '--zx-dt-chip-index': props.arriving }"
  >
    <span data-part="content">
      <span data-part="name">{{ label }}</span>
      <template v-if="value.kind === 'text'">
        <DataTableOperator
          :value="value.op ?? 'contains'"
          :choices="textFilterOps"
          @change="update({ ...value, op: $event as TextFilterOp })"
        />
        <input
          v-if="value.op !== 'is empty' && value.op !== 'is not empty'"
          v-field-value="{ value: value.query }"
          data-part="input"
          :aria-label="`${label} filter text`"
          placeholder="text"
          @input="update({ ...value, query: ($event.target as HTMLInputElement).value })"
        />
      </template>
      <template v-else-if="value.kind === 'number'">
        <span data-part="word">from</span>
        <DataTableNumberBound :name="`${label} min`" placeholder="min" :value="value.min" @change="update({ ...value, min: $event })" />
        <span data-part="word">to</span>
        <DataTableNumberBound :name="`${label} max`" placeholder="max" :value="value.max" @change="update({ ...value, max: $event })" />
      </template>
      <template v-else-if="value.kind === 'date'">
        <DataTableOperator
          :value="value.op ?? 'between'"
          :choices="dateFilterOps"
          @change="update({ ...value, op: $event as DateFilterOp })"
        />
        <DatePicker
          variant="ghost"
          typeable
          fit-label
          :mode="(value.op ?? 'between') === 'between' ? 'range' : 'single'"
          :presets="(value.op ?? 'between') === 'between' ? datePresets() : undefined"
          placeholder="any day"
          :aria-label="`${label} filter date`"
          :value="dateValue"
          @value-change="setDate"
        />
      </template>
      <template v-else>
        <DropdownMenu>
          <DropdownTrigger>
            <button type="button" data-part="word">{{ word }}</button>
          </DropdownTrigger>
          <DropdownContent :width="144" align="start">
            <MenuItem
              v-for="choice in ['is', 'is not'] as const"
              :key="choice"
              :value="choice"
              :label="capital(choice)"
              :checked="choice === (value.op ?? 'is')"
              @select="setOptionOp(choice)"
            />
          </DropdownContent>
        </DropdownMenu>
        <DropdownMenu :open="menuOpen" @open-change="menuOpen = $event">
          <DropdownTrigger>
            <button type="button" data-part="value" :data-empty="picked.length ? undefined : ''">
              <template v-if="picked.length === 0">any</template>
              <template v-else>
                <span aria-hidden="true">
                  <span
                    v-for="option in picked.filter((each) => each.color).slice(0, 4)"
                    :key="option.value"
                    class="zx-data-table-dot"
                    :style="{ background: badgeDot(option.color) }"
                  ></span>
                </span>{{ picked.length > 1 ? `${picked.length} items` : picked[0]?.label }}
              </template>
            </button>
          </DropdownTrigger>
          <DropdownContent :width="192" multiple>
            <MenuItem
              v-for="option in options"
              :key="option.value"
              :value="option.value"
              :label="option.label"
              :checked="values.includes(option.value)"
              :close-on-click="false"
              @select="toggle(option.value)"
            >
              <template v-if="option.color" #leading>
                <span class="zx-data-table-dot" :style="{ background: badgeDot(option.color) }"></span>
              </template>
            </MenuItem>
          </DropdownContent>
        </DropdownMenu>
      </template>
      <Tooltip content="Remove filter">
        <button type="button" data-part="remove" :aria-label="`Remove the ${label} filter`" @click="props.table.setFilter(props.filter.id, null)">
          <Icon :glyph="close" />
        </button>
      </Tooltip>
    </span>
  </div>
</template>
