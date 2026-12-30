<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/input-copy.css";
import {
  inputCopyAttrs,
  inputCopyBehavior,
  inputCopyButtonAttrs,
  inputCopyIdle,
  inputCopyLabelAttrs,
} from "@zerx-ui/core/input-copy";
import { shallowRef, useId } from "vue";
import { useBehavior } from "./adapter.ts";
import { inputCopyProps } from "./input-copy.props.ts";
import InputCopyButton from "./InputCopyButton.vue";
import Tooltip from "./Tooltip.vue";

const props = defineProps(inputCopyProps);
const emit = defineEmits<{ copy: [] }>();

const state = shallowRef(inputCopyIdle);
/** icon 变体里 tooltip 自己想要的开合。 */
const wanted = shallowRef(false);
const id = useId();
const labelId = useId();
const root = useBehavior(inputCopyBehavior, () => ({
  value: props.value,
  disabled: props.disabled,
  tooltipShown: state.value.tooltip ?? wanted.value,
  onCopy: () => emit("copy"),
  onStateChange: (next) => (state.value = next),
}));

const button = () => ({
  ...inputCopyButtonAttrs({
    id,
    labelId: props.label ? labelId : undefined,
    disabled: props.disabled,
    status: state.value.status,
  }),
  value: props.value,
  variant: props.variant,
  align: props.align,
});
</script>

<template>
  <div v-bind="inputCopyAttrs(props)" :ref="root.ref">
    <span v-if="props.label" v-bind="inputCopyLabelAttrs({ id: labelId })">{{ props.label }}</span>
    <Tooltip
      v-if="props.variant === 'icon'"
      :content="state.hint"
      :open="state.tooltip"
      :delay-duration="500"
      :side-offset="2"
      @open-change="wanted = $event"
    >
      <InputCopyButton v-bind="button()" />
    </Tooltip>
    <InputCopyButton v-else v-bind="button()" />
  </div>
</template>
