<script setup lang="ts">
import { addDays, todayDate } from "@zerx-ui/core/date";
import { weekendRange, type HourCycle } from "@zerx-ui/core/date-picker";
import { DatePicker, type CalendarOrientation } from "@zerx-ui/vue";
import { computed } from "vue";

const props = withDefaults(
  defineProps<{
    variant?: "outline" | "ghost";
    mode?: "single" | "range";
    time?: "none" | "time" | "timeRange";
    step?: "15" | "30" | "60";
    hourCycle?: "auto" | "12" | "24";
    presets?: boolean;
    numberOfMonths?: "1" | "2";
    orientation?: CalendarOrientation;
    days?: "all" | "booked";
    showWeekNumber?: boolean;
    size?: "auto" | "default" | "compact";
    clearable?: boolean;
    typeable?: boolean;
    fitLabel?: boolean;
    placeholder?: string;
    disabled?: boolean;
  }>(),
  {
    variant: "ghost",
    mode: "single",
    time: "timeRange",
    step: "15",
    hourCycle: "auto",
    presets: false,
    numberOfMonths: "2",
    orientation: "auto",
    days: "all",
    showWeekNumber: false,
    size: "auto",
    clearable: true,
    typeable: false,
    fitLabel: false,
    placeholder: "",
    disabled: false,
  },
);

const today = todayDate();
const shortcuts = [
  { label: "Next 7 days", range: { from: today, to: addDays(today, 6) } },
  { label: "Next 14 days", range: { from: today, to: addDays(today, 13) } },
  { label: "Next 30 days", range: { from: today, to: addDays(today, 29) } },
  { label: "This weekend", range: weekendRange(today) },
];
const booked = [4, 5, 6, 12, 19, 20].map((offset) => addDays(today, offset));
// The time fields depend on which initial props are present.
const extra = computed(() => ({
  ...(props.time === "time" && { defaultTime: "11:00" }),
  ...(props.time === "timeRange" && { defaultTimeRange: { start: "11:00", end: "12:45" } }),
  ...(props.days === "booked" && { booked, disabledDays: { before: today } }),
}));
</script>

<template>
  <DatePicker
    :key="`${props.mode}-${props.time}`"
    :variant="props.variant"
    :mode="props.mode"
    :step="Number(props.step)"
    :hour-cycle="props.hourCycle === 'auto' ? undefined : (Number(props.hourCycle) as HourCycle)"
    :presets="props.presets ? shortcuts : undefined"
    :number-of-months="props.mode === 'range' ? (props.numberOfMonths === '2' ? 2 : 1) : 1"
    :orientation="props.orientation"
    :show-week-number="props.showWeekNumber"
    :size="props.size === 'auto' ? undefined : props.size"
    :clearable="props.clearable"
    :typeable="props.typeable"
    :fit-label="props.fitLabel"
    :placeholder="props.placeholder || undefined"
    :disabled="props.disabled"
    v-bind="extra"
  />
</template>
