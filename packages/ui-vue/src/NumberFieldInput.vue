<script setup lang="ts">
import { formatNumber, numberFieldInputAttrs, numberFieldInputMode } from "@zerx-ui/core/number-field";
import { mergeProps, onBeforeUnmount, useAttrs } from "vue";
import { vFieldValue } from "./adapter.ts";
import { useNumberField } from "./number-field.props.ts";

defineOptions({ inheritAttrs: false });
/** `keydown` 经行为转发,先于内置按键处理;`preventDefault` 即跳过内置处理。 */
const emit = defineEmits<{ keydown: [event: KeyboardEvent] }>();
const attrs = useAttrs();
const context = useNumberField("NumberFieldInput");

const forward = (event: KeyboardEvent): void => emit("keydown", event);
context.keyDown.current = forward;
onBeforeUnmount(() => {
  if (context.keyDown.current === forward) context.keyDown.current = undefined;
});

function control() {
  const options = context.options();
  const input = context.input();
  return mergeProps(attrs, {
    ...numberFieldInputAttrs(options),
    id: context.inputId(),
    type: "text",
    inputmode: numberFieldInputMode(options),
    autocomplete: "off",
    autocorrect: "off",
    spellcheck: "false",
    placeholder: input.placeholder,
    required: input.required,
    autofocus: input.autoFocus,
    "aria-label": input.ariaLabel,
    "aria-labelledby": input.ariaLabelledby,
    "aria-describedby": input.ariaDescribedby,
    disabled: options.disabled,
    readonly: options.readOnly,
  });
}
/** 只给初值:之后的文字归行为写。 */
function field() {
  const { value, locale, format } = context.options();
  return { defaultValue: formatNumber(value, locale, format) };
}
</script>

<template>
  <input v-bind="control()" v-field-value="field()" />
</template>
