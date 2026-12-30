<script setup lang="ts">
import { sliderEditorAttrs } from "@zerx-ui/core/slider";

/** 紧凑版的数值:两个 `sizer` 按最小、最大值占宽,避免拖动时抖动。 */
const props = defineProps({
  values: { type: Array, required: true },
  min: { type: Number, required: true },
  max: { type: Number, required: true },
  format: { type: Function, required: true },
  label: String,
});
const range = () => props.values.length > 1;
const text = (value: unknown) => (props.format as (value: number) => string)(value as number);
</script>

<template>
  <div data-part="value" data-zx-size="default">
    <span v-for="end in [props.min, props.max]" data-part="sizer" aria-hidden="true">{{ props.label ? `${props.label}: ` : "" }}{{ text(end) }}<template v-if="range()"><span data-part="separator">–</span>{{ text(end) }}</template></span>
    <span data-part="text">
      <span v-if="props.label" data-part="prefix">{{ `${props.label}: ` }}</span>
      <template v-for="(item, index) in props.values" :key="index">
        <span v-if="index > 0" data-part="separator">–</span>
        <span data-part="number" :data-index="index">{{ text(item) }}</span>
        <input v-bind="sliderEditorAttrs(index, range())" type="text" inputmode="decimal" />
      </template>
    </span>
  </div>
</template>
