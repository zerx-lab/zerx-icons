<script setup lang="ts">
import { circleAlert } from "@zerx-ui/core/glyphs";
import {
  inputFieldAttrs,
  inputFieldControlAttrs,
  inputFieldErrorAttrs,
  inputFieldIconAttrs,
  inputFieldInputAttrs,
  inputFieldLabelAttrs,
  inputFieldLabelSizerAttrs,
  inputFieldLabelTextAttrs,
} from "@zerx-ui/core/input-group";
import { computed, inject, mergeProps, shallowRef, useAttrs, useId } from "vue";
import { vFieldValue } from "./adapter.ts";
import Icon from "./Icon.vue";
import { inputFieldProps, inputGroupKey } from "./input-group.props.ts";

defineOptions({ inheritAttrs: false });
const props = defineProps(inputFieldProps);
const emit = defineEmits<{ "update:value": [value: string]; valueChange: [value: string] }>();
defineSlots<{ icon?(): unknown }>();
if (!inject(inputGroupKey, null)) throw new Error("InputField 要放在 InputGroup 里");
const attrs = useAttrs();

const generated = useId();
const errorId = useId();
const inputId = computed(() => props.id ?? generated);
const invalid = computed(() => Boolean(props.error));

/** 受控时父级没接受新值,也要重新渲染一次让文字退回去。 */
const revision = shallowRef(0);
function sync(): void {
  if (props.value !== undefined) revision.value++;
}
function onInput(event: Event): void {
  const next = (event.target as HTMLInputElement).value;
  emit("update:value", next);
  emit("valueChange", next);
  sync();
}

/** `class` 归外层,其余(含 `style`)归 input。 */
function control() {
  const rest = { ...attrs };
  delete rest.class;
  return mergeProps(rest, {
    ...inputFieldInputAttrs({ invalid: invalid.value, errorId }),
    id: inputId.value,
    type: props.type,
    disabled: props.disabled,
    ...(props.readOnly && { readonly: true }),
    onInput,
    onCompositionend: sync,
  });
}
function field() {
  // 读一下 revision,它变化时指令才会重新写值。
  void revision.value;
  return { value: props.value, defaultValue: props.defaultValue };
}
</script>

<template>
  <div v-bind="inputFieldAttrs({ disabled: props.disabled, invalid })" :class="attrs.class">
    <label v-bind="inputFieldLabelAttrs({ labelHidden: props.labelHidden })" :for="inputId">
      <span v-bind="inputFieldLabelSizerAttrs()">{{ props.label }}</span>
      <span v-bind="inputFieldLabelTextAttrs()">{{ props.label }}</span>
    </label>
    <div v-bind="inputFieldControlAttrs()">
      <span v-if="$slots.icon" v-bind="inputFieldIconAttrs()"><slot name="icon" /></span>
      <input v-bind="control()" v-field-value="field()" />
    </div>
    <div v-if="props.error" v-bind="inputFieldErrorAttrs({ id: errorId })">
      <Icon :glyph="circleAlert" :stroke-width="2" />
      <span>{{ props.error }}</span>
    </div>
  </div>
</template>
