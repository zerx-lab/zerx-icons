<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/date-picker.css";
import type { CalendarValue, DateRange } from "@zerx-ui/core/calendar";
import { startOfMonth, todayDate, toRange } from "@zerx-ui/core/date";
import {
  calendarRestoring,
  dateClearAttrs,
  dateInputAttrs,
  dateInputBehavior,
  dateLabelSlots,
  datePickerAttrs,
  datePickerBehavior,
  datePickerFormValue,
  datePickerOrientation,
  datePickerPick,
  dateSegmentAttrs,
  discardDateDraft,
  formatDateLabel,
  parseDateInput,
  parseRangeInput,
  presetAttrs,
  presetSelected,
  presetsAttrs,
  presetsBehavior,
  quietFocusTarget,
  setTimeRange,
  type TimeField,
  type TimeRange,
} from "@zerx-ui/core/date-picker";
import { calendar as calendarGlyph, close } from "@zerx-ui/core/glyphs";
import { computed, shallowRef, useId, watch } from "vue";
import { useBehavior, useControllable, usePresence } from "./adapter.ts";
import Calendar from "./Calendar.vue";
import { datePickerProps } from "./date-picker.props.ts";
import DatePickerTimeSegment from "./DatePickerTimeSegment.vue";
import Icon from "./Icon.vue";
import Popover from "./Popover.vue";
import { useToday } from "./today.ts";

const props = defineProps(datePickerProps);
const emit = defineEmits<{
  "update:value": [value: CalendarValue];
  valueChange: [value: CalendarValue];
  "update:open": [open: boolean];
  openChange: [open: boolean];
  "update:time": [time: string | null];
  timeChange: [time: string | null];
  "update:timeRange": [range: TimeRange | null];
  timeRangeChange: [range: TimeRange | null];
}>();

const today = useToday();
const generated = useId();
const id = computed(() => props.id ?? generated);
const range = computed(() => props.mode === "range");
const value = useControllable<CalendarValue>(
  () => props.value,
  props.defaultValue,
  (next) => {
    emit("update:value", next);
    emit("valueChange", next);
  },
);
const hasTime = computed(() => !range.value && (props.time !== undefined || props.defaultTime !== undefined));
const hasTimeRange = computed(
  () => !range.value && !hasTime.value && (props.timeRange !== undefined || props.defaultTimeRange !== undefined),
);
const time = useControllable<string | null>(
  () => props.time,
  props.defaultTime ?? null,
  (next) => {
    emit("update:time", next);
    emit("timeChange", next);
  },
);
const timeRange = useControllable<TimeRange | null>(
  () => props.timeRange,
  props.defaultTimeRange ?? null,
  (next) => {
    emit("update:timeRange", next);
    emit("timeRangeChange", next);
  },
);
const open = useControllable<boolean>(
  () => props.open,
  props.defaultOpen,
  (next) => {
    emit("update:open", next);
    emit("openChange", next);
  },
);
const setOpen = (next: boolean) => (open.value = next);
const months = computed(() => props.numberOfMonths ?? (range.value ? 2 : 1));
const resolveOrientation = () =>
  props.orientation !== "auto" || (months.value === 1 && !props.presets?.length) || typeof window === "undefined"
    ? props.orientation
    : datePickerOrientation(
        props.cellSize ?? (props.size === "compact" ? 32 : 36),
        props.showWeekNumber,
        !!props.presets?.length,
        months.value,
      );
const draft = shallowRef<DateRange | null>(null);
const typed = shallowRef<CalendarValue>(null);
const monthOf = () => startOfMonth(toRange(typed.value ?? value.value)?.from ?? todayDate());
const month = shallowRef(monthOf());
const layout = shallowRef(resolveOrientation());
const timeField = shallowRef<TimeField | null>(null);
watch(open, (next) => {
  if (next) {
    month.value = monthOf();
    layout.value = resolveOrientation();
  } else {
    draft.value = null;
    typed.value = null;
  }
});

let group: HTMLElement | null = null;
// 只在模板里赋值,类型检查看不到;直接写 `: HTMLElement | null = null` 会被收窄成 `null`。
let datePanel = null as HTMLElement | null;
const picker = useBehavior(datePickerBehavior, () => ({
  open: open.value,
  disabled: props.disabled,
  onOpenChange: setOpen,
  onClear: () => {
    draft.value = null;
    typed.value = null;
    value.value = null;
    if (hasTime.value) time.value = null;
    if (hasTimeRange.value) timeRange.value = null;
  },
}));
function setRoot(element: unknown): void {
  group = element as HTMLElement | null;
  picker.ref(group);
}

function pick(next: CalendarValue): void {
  discardDateDraft(group?.querySelector<HTMLInputElement>("[data-kind='date'] input"));
  typed.value = null;
  const result = datePickerPick(next, calendarRestoring(datePanel));
  draft.value = result.draft;
  if (result.emit) value.value = result.emit.value;
  if (result.close) picker.handle()?.closeSoon();
}

const parse = (text: string): CalendarValue =>
  range.value
    ? parseRangeInput(text, { today: today.value, locale: props.locale })
    : parseDateInput(text, { today: today.value, locale: props.locale });

const label = computed(() => formatDateLabel({ value: value.value, today: today.value, locale: props.locale }));
const hint = computed(() => props.placeholder ?? (range.value ? "Pick dates" : "Pick a date"));
const slots = computed(() =>
  dateLabelSlots({ value: value.value, today: today.value, locale: props.locale }, range.value),
);
const showClear = computed(() => {
  const hasValue =
    value.value !== null || (hasTime.value && !!time.value) || (hasTimeRange.value && !!timeRange.value);
  return props.variant === "outline" && props.clearable && !props.disabled && hasValue;
});
const initialClear = showClear.value;
let toggled = false;
watch(showClear, () => (toggled = true), { flush: "sync" });
const { mounted: clearMounted, ref: clearRef } = usePresence(
  () => showClear.value,
  () => ({ kind: "fade", appear: toggled || !initialClear }),
);

const fields = computed<TimeField[]>(() => (hasTime.value ? ["time"] : hasTimeRange.value ? ["start", "end"] : []));
const timeOf = (field: TimeField): string | null =>
  field === "time"
    ? time.value
    : ((field === "start" ? timeRange.value?.start : timeRange.value?.end) ?? null);
function toggleTimeField(field: TimeField, next: boolean): void {
  timeField.value = next ? field : timeField.value === field ? null : timeField.value;
}
function commitTime(field: TimeField, next: string): void {
  if (field === "time") time.value = next;
  else timeRange.value = setTimeRange(timeRange.value, field, next);
}

const segment = computed(() => ({
  id: id.value,
  open: open.value,
  disabled: props.disabled,
  typeable: props.typeable,
}));

const input = useBehavior(dateInputBehavior, () => ({
  text: label.value ?? "",
  open: open.value,
  onOpenChange: setOpen,
  onDraft: (text: string | null) => {
    const parsed = text === null ? null : parse(text);
    typed.value = parsed;
    const first = toRange(parsed)?.from;
    if (first) month.value = startOfMonth(first);
  },
  onCommit: (text: string) => {
    draft.value = null;
    const parsed = text ? parse(text) : null;
    if (!text || parsed) value.value = parsed;
  },
  popup: () => datePanel,
}));

const popover = computed(() => ({
  onOpenChange: setOpen,
  anchor: () => group,
  initialFocus: props.typeable
    ? undefined
    : () => datePanel?.querySelector<HTMLElement>("[data-part='day'][tabindex='0']"),
  returnFocus: () => {
    if (!props.typeable) return group?.querySelector<HTMLElement>("button[data-kind='date']");
    const field = group?.querySelector<HTMLInputElement>("[data-kind='date'] input");
    return field && quietFocusTarget(field);
  },
}));

const presets = useBehavior(presetsBehavior, () => ({
  onPick: (next: { from: string; to: string }) => {
    draft.value = null;
    typed.value = null;
    value.value = next;
    month.value = startOfMonth(next.from);
  },
}));
</script>

<template>
  <div
    v-bind="datePickerAttrs({ variant: props.variant, size: props.size, disabled: props.disabled, 'aria-label': props.ariaLabel })"
    :ref="setRoot"
  >
    <div data-part="highlight" aria-hidden="true"></div>
    <input
      v-if="props.name"
      type="hidden"
      :name="props.name"
      :value="datePickerFormValue(value, hasTime ? time : undefined, hasTimeRange ? timeRange : undefined)"
    />
    <label v-if="props.typeable" v-bind="dateSegmentAttrs(segment)">
      <span v-if="props.variant === 'outline'" data-part="icon">
        <Icon :glyph="calendarGlyph" />
      </span>
      <span data-part="sizer">
        <template v-if="props.fitLabel">
          <span data-part="measure" aria-hidden="true">{{ label ?? hint }}</span>
        </template>
        <template v-else>
          <span data-part="measure" aria-hidden="true">
            <span v-for="(slot, index) in slots" :key="index" data-part="slot">
              <span v-for="text in slot" :key="text">{{ text }}</span>
            </span>
          </span>
          <span data-part="measure" aria-hidden="true">{{ hint }}</span>
        </template>
        <input
          v-bind="dateInputAttrs({ ...segment, 'aria-label': props.ariaLabel, labelled: props.id !== undefined })"
          :placeholder="hint"
          type="text"
          size="1"
          autocomplete="off"
          spellcheck="false"
          :ref="input.ref"
        />
      </span>
    </label>
    <button
      v-else
      type="button"
      v-bind="
        dateSegmentAttrs({ ...segment, 'aria-label': props.ariaLabel ? `${props.ariaLabel}: ${label ?? hint}` : undefined })
      "
    >
      <span v-if="props.variant === 'outline'" data-part="icon">
        <Icon :glyph="calendarGlyph" />
      </span>
      <span data-part="sizer">
        <template v-if="!props.fitLabel">
          <span data-part="measure" aria-hidden="true">
            <span v-for="(slot, index) in slots" :key="index" data-part="slot">
              <span v-for="text in slot" :key="text">{{ text }}</span>
            </span>
          </span>
          <span data-part="measure" aria-hidden="true">{{ hint }}</span>
        </template>
        <span data-part="value" :data-placeholder="label ? undefined : ''">{{ label ?? hint }}</span>
      </span>
    </button>
    <span v-if="fields.length > 0" data-part="separator" aria-hidden="true"></span>
    <DatePickerTimeSegment
      v-for="field in fields"
      :key="field"
      :field="field"
      :value="timeOf(field)"
      :start="timeRange?.start ?? null"
      :step="props.step"
      :locale="props.locale"
      :hour-cycle="props.hourCycle"
      :size="props.size"
      :disabled="props.disabled"
      :open="timeField === field"
      @open-change="toggleTimeField(field, $event)"
      @commit="commitTime(field, $event)"
    />
    <button v-if="clearMounted" type="button" v-bind="dateClearAttrs()" :ref="clearRef">
      <Icon :glyph="close" />
    </button>
    <Popover
      shield
      :open="open && !props.disabled"
      :options="popover"
      :panel="{ class: 'zx-date-picker-popover', size: props.size, stacked: range && layout === 'vertical' }"
      :panel-ref="(element) => (datePanel = element as HTMLElement | null)"
    >
      <div data-part="layout">
        <Calendar
          :mode="props.mode"
          :required="!range"
          :value="typed ?? draft ?? value"
          :month="month"
          :number-of-months="months"
          :orientation="layout"
          :booked="props.booked"
          :available="props.available"
          :disabled="props.disabledDays"
          :min="props.min"
          :max="props.max"
          :day-detail="props.dayDetail"
          :cell-size="props.cellSize"
          :show-week-number="props.showWeekNumber"
          :week-starts-on="props.weekStartsOn"
          :locale="props.locale ?? 'en-US'"
          :size="props.size"
          @value-change="pick"
          @month-change="month = $event"
        />
        <div v-if="range && !!props.presets?.length" v-bind="presetsAttrs()" :ref="presets.ref">
          <div data-part="highlight" aria-hidden="true"></div>
          <button
            v-for="preset in props.presets"
            :key="preset.label"
            type="button"
            v-bind="presetAttrs(preset, presetSelected(preset, value))"
          >
            {{ preset.label }}
          </button>
        </div>
      </div>
    </Popover>
  </div>
</template>
