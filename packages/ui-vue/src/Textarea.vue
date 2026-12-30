<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/textarea.css";
import { textareaAttrs } from "@zerx-ui/core/textarea";
import { mergeProps, shallowRef, useAttrs } from "vue";
import { vFieldValue } from "./adapter.ts";
import { textareaProps } from "./textarea.props.ts";

defineOptions({ inheritAttrs: false });
const props = defineProps(textareaProps);
const emit = defineEmits<{ "update:value": [value: string]; valueChange: [value: string] }>();
const attrs = useAttrs();

/** 受控时父级没接受新值,也要重新渲染一次让文字退回去。 */
const revision = shallowRef(0);
function sync(): void {
  if (props.value !== undefined) revision.value++;
}
function onInput(event: Event): void {
  const next = (event.target as HTMLTextAreaElement).value;
  emit("update:value", next);
  emit("valueChange", next);
  sync();
}

function control() {
  return mergeProps({ ...textareaAttrs(props) }, attrs, {
    ...(props.readOnly && { readonly: true }),
    "aria-label": props.ariaLabel,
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
  <textarea v-bind="control()" v-field-value="field()"></textarea>
</template>
