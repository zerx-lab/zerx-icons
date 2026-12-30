<script setup lang="ts">
import {
  endSlots,
  formatDuration,
  formatTime,
  minutesOf,
  timeListAttrs,
  timeListBehavior,
  timeOfMinutes,
  timeOptionAttrs,
  timeSamples,
  timeSlots,
  type HourCycle,
  type TimeField,
} from "@zerx-ui/core/date-picker";
import { computed, type PropType } from "vue";
import { useBehavior } from "./adapter.ts";

const props = defineProps({
  id: { type: String, required: true },
  field: { type: String as PropType<TimeField>, required: true },
  value: { type: String as PropType<string | null>, default: null },
  start: { type: String as PropType<string | null>, default: null },
  step: { type: Number, required: true },
  locale: String,
  hourCycle: Number as PropType<HourCycle>,
  listRef: { type: Function as PropType<(element: unknown) => void>, required: true },
});

const date = new Date();
const now = timeOfMinutes(date.getHours() * 60 + date.getMinutes());
const slots = computed(() => (props.field === "end" ? endSlots(props.start, props.step, now) : timeSlots(props.step)));
const fallback = computed(() => (props.field === "end" ? timeOfMinutes(minutesOf(props.start ?? now) + 60) : now));
const samples = computed(() => [...new Set(timeSamples(props.locale, props.hourCycle))]);
const list = useBehavior(timeListBehavior, () => ({ target: props.value ?? fallback.value }));

function setList(element: unknown): void {
  props.listRef(element);
  list.ref(element as Element | null);
}
</script>

<template>
  <div data-part="viewport" data-zx-scroll-fade="y">
    <div v-bind="timeListAttrs({ id: props.id, field: props.field, withDuration: props.field === 'end' && !!props.start })" :ref="setList">
      <div data-part="highlight" aria-hidden="true"></div>
      <div v-for="slot in slots" :key="slot.time" v-bind="timeOptionAttrs(props.id, slot, slot.time === props.value)">
        <span data-part="sizer">
          <span v-for="sample in samples" :key="sample" data-part="measure" aria-hidden="true">{{ sample }}</span>
          <span data-part="time">{{ formatTime(slot.time, props.locale, props.hourCycle) }}</span>
        </span>
        <span v-if="slot.duration !== undefined && !!props.start" data-part="duration">{{ formatDuration(slot.duration) }}</span>
      </div>
    </div>
  </div>
</template>
