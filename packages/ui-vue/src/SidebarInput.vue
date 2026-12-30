<script setup lang="ts">
import { sidebarPart } from "@zerx-ui/core/sidebar";
import { shallowRef } from "vue";
import { vFieldValue } from "./adapter.ts";
import { sidebarInputProps } from "./sidebar.props.ts";

const props = defineProps(sidebarInputProps);
const emit = defineEmits<{ "update:value": [value: string]; valueChange: [value: string] }>();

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
function field() {
  // 读一下 revision,它变化时指令才会重新写值。
  void revision.value;
  return { value: props.value, defaultValue: props.defaultValue };
}
</script>

<template>
  <input v-bind="sidebarPart('input')" v-field-value="field()" @input="onInput" @compositionend="sync" />
</template>
