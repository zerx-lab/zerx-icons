<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/kbd.css";
import { kbdAttrs } from "@zerx-ui/core/kbd";
import { Comment, Text, type VNode } from "vue";
import { kbdProps } from "./kbd.props.ts";

const props = defineProps(kbdProps);
const slots = defineSlots<{ default?(): VNode[] }>();

/** 内容是纯文字时返回它,决定键帽用哪种字体。 */
function plainText(): string | undefined {
  let text = "";
  for (const node of slots.default?.() ?? []) {
    if (node.type === Text) text += node.children as string;
    else if (node.type !== Comment) return undefined;
  }
  return text || undefined;
}
</script>

<template>
  <kbd v-bind="kbdAttrs({ tone: props.tone, text: plainText() })"><slot /></kbd>
</template>
