<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/number-field.css";
import { numberFieldAttrs, numberFieldBehavior, type NumberFieldOptions } from "@zerx-ui/core/number-field";
import { provide, shallowRef, useId } from "vue";
import { useBehavior, useControllable, vFieldValue } from "./adapter.ts";
import { numberFieldKey, numberFieldProps, type NumberFieldContext } from "./number-field.props.ts";
import NumberFieldGroup from "./NumberFieldGroup.vue";

const props = defineProps(numberFieldProps);
const emit = defineEmits<{ "update:value": [value: number | null]; valueChange: [value: number | null] }>();
defineSlots<{ default?(): unknown }>();

const current = useControllable<number | null>(
  () => props.value,
  props.defaultValue,
  (next) => {
    emit("update:value", next);
    emit("valueChange", next);
  },
);

/** 行为认识的那些选项;可选属性没传时保持缺省。 */
function options(): NumberFieldOptions {
  return {
    value: current.value,
    min: props.min,
    max: props.max,
    step: props.step,
    largeStep: props.largeStep,
    smallStep: props.smallStep,
    format: props.format,
    locale: props.locale,
    size: props.size,
    steppers: props.steppers,
    disabled: props.disabled,
    readOnly: props.readOnly,
    invalid: props.invalid,
  };
}

const generated = useId();
const keyDown: NumberFieldContext["keyDown"] = {};
provide(numberFieldKey, { options, inputId: () => props.id ?? generated, input: () => props, keyDown });

// 父级没接受新值时也要再调一次 `update`,行为才能把输入框退回去。
const revision = shallowRef(0);
const field = useBehavior(numberFieldBehavior, () => {
  void revision.value;
  return {
    ...options(),
    onValueChange: (next: number | null) => {
      current.value = next;
      revision.value++;
    },
    onInputKeyDown: (event: KeyboardEvent) => keyDown.current?.(event),
  };
});
</script>

<template>
  <div v-bind="numberFieldAttrs(options())" :ref="field.ref">
    <slot><NumberFieldGroup /></slot>
    <input
      v-if="props.name !== undefined"
      v-field-value="{ defaultValue: String(current ?? '') }"
      type="hidden"
      :name="props.name"
      :disabled="props.disabled"
    />
  </div>
</template>
