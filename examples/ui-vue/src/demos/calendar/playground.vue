<script setup lang="ts">
import { addDays, todayDate, type WeekStart } from "@zerx-ui/core/date";
import { Calendar, type CalendarMode, type CalendarOrientation } from "@zerx-ui/vue";

const props = withDefaults(
  defineProps<{
    mode?: CalendarMode;
    numberOfMonths?: "1" | "2";
    orientation?: CalendarOrientation;
    cellSize?: "auto" | "40" | "44" | "48";
    days?: "all" | "booked" | "weekdays";
    showWeekNumber?: boolean;
    showOutsideDays?: boolean;
    fill?: boolean;
    required?: boolean;
    weekStartsOn?: "auto" | "0" | "1" | "6";
  }>(),
  {
    mode: "range",
    numberOfMonths: "2",
    orientation: "auto",
    cellSize: "auto",
    days: "all",
    showWeekNumber: false,
    showOutsideDays: true,
    fill: false,
    required: false,
    weekStartsOn: "auto",
  },
);

const today = todayDate();
const rules = {
  all: {},
  booked: { booked: [4, 5, 6, 12, 19, 20].map((offset) => addDays(today, offset)), disabled: { before: today } },
  weekdays: { available: { dayOfWeek: [1, 2, 3, 4, 5] } },
};
</script>

<template>
  <Calendar
    :key="props.mode"
    :mode="props.mode"
    :number-of-months="props.numberOfMonths === '2' ? 2 : 1"
    :orientation="props.orientation"
    :cell-size="props.cellSize === 'auto' ? undefined : Number(props.cellSize)"
    :show-week-number="props.showWeekNumber"
    :show-outside-days="props.showOutsideDays"
    :fill="props.fill"
    :required="props.required"
    :week-starts-on="props.weekStartsOn === 'auto' ? undefined : (Number(props.weekStartsOn) as WeekStart)"
    v-bind="rules[props.days]"
  />
</template>
