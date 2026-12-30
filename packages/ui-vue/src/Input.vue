<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/input.css";
import { file as fileGlyph, minus, plus } from "@zerx-ui/core/glyphs";
import {
  inputAttrs,
  inputFileBehavior,
  inputIconAttrs,
  inputNumberBehavior,
  inputStepAttrs,
  inputStepsAttrs,
  inputWrapperAttrs,
} from "@zerx-ui/core/input";
import { computed, mergeProps, shallowRef, useAttrs } from "vue";
import { useBehavior, vFieldValue } from "./adapter.ts";
import Icon from "./Icon.vue";
import { inputProps } from "./input.props.ts";

// 透传的属性(含 class、style)总是落在 input 上,不落在 file / number 的外层。
defineOptions({ inheritAttrs: false });
const props = defineProps(inputProps);
const emit = defineEmits<{
  "update:value": [value: string];
  valueChange: [value: string];
  filesChange: [files: File[]];
}>();
const attrs = useAttrs();

const file = computed(() => props.type === "file");
const wrapper = computed(() => inputWrapperAttrs(props));
const locked = computed(() => props.disabled || props.readOnly);
const NONE = {};
const filePicker = useBehavior(inputFileBehavior, () => ({
  onFilesChange: (files: File[]) => emit("filesChange", files),
}));
const steps = useBehavior(inputNumberBehavior, () => NONE);

/** 受控时父级没接受新值,也要重新渲染一次让文字退回去。 */
const revision = shallowRef(0);
function sync(): void {
  if (props.value !== undefined) revision.value++;
}
function onInput(event: Event): void {
  if (file.value) return;
  const next = (event.target as HTMLInputElement).value;
  emit("update:value", next);
  emit("valueChange", next);
  sync();
}

function control() {
  return mergeProps({ ...inputAttrs(props) }, attrs, {
    type: props.type,
    disabled: props.disabled,
    ...(props.readOnly && { readonly: true }),
    "aria-label": props.ariaLabel,
    onInput,
    onCompositionend: sync,
  });
}
function field() {
  // 读一下 revision,它变化时指令才会重新写值。
  void revision.value;
  return file.value ? {} : { value: props.value, defaultValue: props.defaultValue };
}
</script>

<template>
  <input v-if="!wrapper" v-bind="control()" v-field-value="field()" />
  <!-- 按类型换一个节点:外层的行为跟着重建。 -->
  <div v-else :key="props.type" v-bind="wrapper" :ref="file ? filePicker.ref : steps.ref">
    <Icon v-if="file" :glyph="fileGlyph" v-bind="inputIconAttrs()" />
    <input v-bind="control()" v-field-value="field()" />
    <span v-if="!file" v-bind="inputStepsAttrs()">
      <button v-bind="inputStepAttrs(-1)" :disabled="locked"><Icon :glyph="minus" /></button>
      <button v-bind="inputStepAttrs(1)" :disabled="locked"><Icon :glyph="plus" /></button>
    </span>
  </div>
</template>
