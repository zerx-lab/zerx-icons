<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/radio-group.css";
import { radioGroupAttrs, radioGroupBehavior, type RadioGroupBehaviorOptions } from "@zerx-ui/core/radio-group";
import { onUpdated, provide, useId, watch } from "vue";
import { useBehavior, useControllable } from "./adapter.ts";
import { radioGroupKey, radioGroupProps } from "./radio-group.props.ts";

const props = defineProps(radioGroupProps);
const emit = defineEmits<{ "update:value": [value: string]; valueChange: [value: string] }>();
defineSlots<{ default?(): unknown }>();

const selected = useControllable<string | undefined>(
  () => props.value,
  props.defaultValue,
  (next) => {
    if (next === undefined) return;
    emit("update:value", next);
    emit("valueChange", next);
  },
);
const id = useId();
provide(radioGroupKey, {
  value: () => selected.value,
  name: () => props.name ?? (props.required ? id : undefined),
  required: () => props.required,
});

const options = (): RadioGroupBehaviorOptions => ({
  value: selected.value,
  onValueChange: (next) => (selected.value = next),
});
const group = useBehavior(radioGroupBehavior, options);
// 隐藏的原生 radio 后来才出现(改了 name / required,或增加了行)时,让行为重新同步它们。
const sync = () => group.handle()?.update(options());
watch(() => [props.name, props.required], sync, { flush: "post" });
onUpdated(sync);
</script>

<template>
  <div v-bind="radioGroupAttrs({ size: props.size, ariaLabel: props.ariaLabel })" :ref="group.ref">
    <div data-part="indicator" aria-hidden="true"></div>
    <div data-part="highlight" aria-hidden="true"></div>
    <slot />
    <div data-part="focus-ring" aria-hidden="true"></div>
  </div>
</template>
