<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/code-block.css";
import {
  CODE_COPY_IDLE,
  codeBlockAttrs,
  codeBlockBehavior,
  codeBlockLines,
  codeBodyAttrs,
  type CodeCopyState,
} from "@zerx-ui/core/code-block";
import { computed, shallowRef, type VNode } from "vue";
import { hasContent, useBehavior } from "./adapter.ts";
import { codeBlockProps } from "./code-block.props.ts";
import { CodeLines } from "./code-lines.ts";
import CodeCopyButton from "./CodeCopyButton.vue";

const props = defineProps(codeBlockProps);
const emit = defineEmits<{ copy: [] }>();
const slots = defineSlots<{ default?(): VNode[]; title?(): unknown }>();

const state = shallowRef<CodeCopyState>(CODE_COPY_IDLE);
const block = useBehavior(codeBlockBehavior, () => ({
  code: props.code,
  onCopy: () => emit("copy"),
  onCopyStateChange: (next: CodeCopyState) => (state.value = next),
}));
// 默认插槽自带内容时模板不读它,也就不分词。
const lines = computed(() => codeBlockLines(props));
/** 插槽的内容只在渲染时看得到。 */
const custom = (): boolean => hasContent(slots.default?.());
</script>

<template>
  <div
    v-bind="codeBlockAttrs({ size: props.size, wrap: props.wrap, hideHeader: props.hideHeader, lineNumbers: props.lineNumbers && !custom() })"
    :ref="block.ref"
  >
    <CodeCopyButton v-if="props.hideHeader" :state="state" />
    <div v-else data-part="header">
      <span data-part="title" dir="auto"><slot name="title">{{ props.title || props.language }}</slot></span>
      <CodeCopyButton :state="state" />
    </div>
    <div v-bind="codeBodyAttrs({ maxHeight: props.maxHeight })" :style="props.maxHeight === undefined ? undefined : { maxHeight: `${props.maxHeight}px` }">
      <slot v-if="custom()" />
      <CodeLines v-else :lines="lines" :line-numbers="props.lineNumbers" />
    </div>
  </div>
</template>
