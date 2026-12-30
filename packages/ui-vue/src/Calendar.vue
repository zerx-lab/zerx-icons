<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/calendar.css";
import {
  calendarBehavior,
  calendarModel,
  calendarMonth,
  calendarNavAttrs,
  calendarNavTooltip,
  initialCalendarView,
  monthGridAttrs,
  type CalendarOptions,
  type CalendarValue,
  type CalendarView,
} from "@zerx-ui/core/calendar";
import { chevronRight } from "@zerx-ui/core/glyphs";
import { computed, shallowRef, useId } from "vue";
import { useBehavior, useControllable } from "./adapter.ts";
import Button from "./Button.vue";
import { calendarProps } from "./calendar.props.ts";
import Icon from "./Icon.vue";
import { useToday } from "./today.ts";
import Tooltip from "./Tooltip.vue";
import TooltipGroup from "./TooltipGroup.vue";

const props = defineProps(calendarProps);
const emit = defineEmits<{
  "update:value": [value: CalendarValue];
  valueChange: [value: CalendarValue];
  "update:month": [month: string];
  monthChange: [month: string];
}>();

const local = useToday();
const today = computed(() => props.today ?? local.value);
const value = useControllable<CalendarValue>(
  () => props.value,
  props.defaultValue,
  (next) => {
    emit("update:value", next);
    emit("valueChange", next);
  },
);
const options = computed<CalendarOptions>(() => ({
  mode: props.mode,
  required: props.required,
  min: props.min,
  max: props.max,
  booked: props.booked,
  available: props.available,
  disabled: props.disabled,
  dayDetail: props.dayDetail,
  numberOfMonths: props.numberOfMonths,
  orientation: props.orientation,
  cellSize: props.cellSize,
  fill: props.fill,
  showWeekNumber: props.showWeekNumber,
  showOutsideDays: props.showOutsideDays,
  weekStartsOn: props.weekStartsOn,
  locale: props.locale,
  startMonth: props.startMonth,
  endMonth: props.endMonth,
  autoFocus: props.autoFocus,
  hideNavigation: props.hideNavigation,
  size: props.size,
}));
// `null`:还没翻过页,跟着 `today` 走。
const chosenMonth = useControllable<string | null>(
  () => props.month,
  props.defaultMonth ?? null,
  (next) => {
    if (next === null) return;
    emit("update:month", next);
    emit("monthChange", next);
  },
);
const month = computed(() => calendarMonth(chosenMonth.value ?? today.value, options.value));
const view = shallowRef<CalendarView>(initialCalendarView);
const id = useId();
const model = computed(() =>
  calendarModel({ ...options.value, id, value: value.value, month: month.value, view: view.value, today: today.value }),
);
const rootAttrs = computed(() => {
  const { style: _style, ...attrs } = model.value.root;
  return attrs;
});

const root = useBehavior(calendarBehavior, () => ({
  ...options.value,
  value: value.value,
  month: month.value,
  view: view.value,
  onValueChange: (next: CalendarValue) => (value.value = next),
  onMonthChange: (next: string) => (chosenMonth.value = next),
  onViewChange: (next: CalendarView) => (view.value = next),
}));

const directions = ["previous", "next"] as const;
</script>

<template>
  <div v-bind="rootAttrs" :style="model.root.style" :ref="root.ref">
    <div v-if="!props.hideNavigation" data-part="nav">
      <div data-part="nav-highlight" aria-hidden="true"></div>
      <TooltipGroup :delay-duration="200">
        <Tooltip v-for="direction in directions" :key="direction" :content="calendarNavTooltip(direction)">
          <Button
            variant="ghost"
            size="icon"
            v-bind="calendarNavAttrs(direction, direction === 'previous' ? model.previousDisabled : model.nextDisabled)"
          >
            <Icon :glyph="chevronRight" />
          </Button>
        </Tooltip>
      </TooltipGroup>
    </div>
    <div data-part="months">
      <div data-part="highlight" aria-hidden="true"></div>
      <div data-part="inner-ring" aria-hidden="true"></div>
      <div data-part="focus-ring" aria-hidden="true"></div>
      <div data-part="sticky-weekdays" aria-hidden="true">
        <span v-if="props.showWeekNumber" data-part="week-number"></span>
        <span v-for="day in model.weekdays" :key="day.long" data-part="weekday">{{ day.short }}</span>
      </div>
      <!-- 月份槽按位置保留,里面的标题和周网格按月份换节点,换月动画靠它。 -->
      <div v-for="(each, index) in model.months" :key="index" data-part="month">
        <div data-part="caption">
          <div :key="each.month" data-part="title" :data-month="each.month" role="status" aria-live="polite">
            {{ each.title }}
          </div>
        </div>
        <div data-part="clip">
          <div :key="each.month" v-bind="monthGridAttrs(model, each)">
            <div role="row" data-part="weekdays">
              <span v-if="props.showWeekNumber" role="columnheader" data-part="week-number" aria-label="Week Number"></span>
              <span v-for="day in model.weekdays" :key="day.long" role="columnheader" data-part="weekday" :aria-label="day.long">{{
                day.short
              }}</span>
            </div>
            <div role="rowgroup" data-part="body">
              <div v-for="week in each.weeks" :key="week.key" role="row" data-part="week">
                <span v-if="props.showWeekNumber" role="rowheader" data-part="week-number">{{ week.number }}</span>
                <div v-for="day in week.days" :key="day.date" v-bind="day.cell">
                  <span v-if="day.ghost" v-bind="day.ghost"></span>
                  <span v-if="day.band" v-bind="day.band"></span>
                  <button v-if="day.button" v-bind="day.button">
                    <span data-part="number">{{ day.day }}</span>
                    <span v-if="day.detail" data-part="detail" :id="day.detailId" :data-tone="day.detail.tone">{{
                      day.detail.text
                    }}</span>
                  </button>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
