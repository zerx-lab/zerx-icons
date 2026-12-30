<script setup lang="ts">
import {
  formatDuration,
  formatTime,
  minutesOf,
  timeFieldBehavior,
  timeInputAttrs,
  timePlaceholders,
  timeSamples,
  timeSegmentAttrs,
  type HourCycle,
  type TimeField,
} from "@zerx-ui/core/date-picker";
import { arrowRight, clock as clockGlyph } from "@zerx-ui/core/glyphs";
import { computed, useId, type PropType } from "vue";
import { useBehavior } from "./adapter.ts";
import DatePickerTimeList from "./DatePickerTimeList.vue";
import Icon from "./Icon.vue";
import Popover from "./Popover.vue";

const props = defineProps({
  field: { type: String as PropType<TimeField>, required: true },
  value: { type: String as PropType<string | null>, default: null },
  /** 起止时间段的开始时间。 */
  start: { type: String as PropType<string | null>, default: null },
  step: { type: Number, required: true },
  locale: String,
  hourCycle: Number as PropType<HourCycle>,
  size: String as PropType<"default" | "compact">,
  disabled: Boolean,
  open: { type: Boolean, required: true },
});
const emit = defineEmits<{ openChange: [open: boolean]; commit: [time: string] }>();

const listId = useId();
// 只在模板里赋值,类型检查看不到;直接写 `: HTMLElement | null = null` 会被收窄成 `null`。
let segment = null as HTMLElement | null;
let list = null as HTMLElement | null;
const text = computed(() => (props.value ? formatTime(props.value, props.locale, props.hourCycle) : ""));
const samples = computed(() => [...timeSamples(props.locale, props.hourCycle), timePlaceholders[props.field], text.value]);
const input = useBehavior(timeFieldBehavior, () => ({
  value: props.value,
  text: text.value,
  open: props.open,
  after: props.field === "end" ? props.start : null,
  onOpenChange: (next: boolean) => emit("openChange", next),
  onCommit: (next: string) => emit("commit", next),
  list: () => list,
}));
const popover = {
  onOpenChange: (next: boolean) => emit("openChange", next),
  anchor: () => segment,
  hole: () => segment?.parentElement,
};
</script>

<template>
  <label v-bind="timeSegmentAttrs(props.field)" :ref="(element) => (segment = element as HTMLElement | null)">
    <span data-part="icon">
      <Icon :glyph="props.field === 'end' ? arrowRight : clockGlyph" />
    </span>
    <span data-part="sizer">
      <span v-for="(sample, index) in samples" :key="index" data-part="measure" aria-hidden="true">{{ sample }}</span>
      <input
        type="text"
        size="1"
        autocomplete="off"
        spellcheck="false"
        :placeholder="timePlaceholders[props.field]"
        v-bind="timeInputAttrs({ field: props.field, open: props.open, listId, disabled: props.disabled })"
        :ref="input.ref"
      />
    </span>
    <span v-if="props.field === 'end'" data-part="duration">{{
      props.start && props.value ? formatDuration(minutesOf(props.value) - minutesOf(props.start)) : ""
    }}</span>
    <Popover shield :open="props.open" :options="popover" :panel="{ class: 'zx-date-picker-times', size: props.size }">
      <DatePickerTimeList
        :id="listId"
        :field="props.field"
        :value="props.value"
        :start="props.start"
        :step="props.step"
        :locale="props.locale"
        :hour-cycle="props.hourCycle"
        :list-ref="(element) => (list = element as HTMLElement | null)"
      />
    </Popover>
  </label>
</template>
