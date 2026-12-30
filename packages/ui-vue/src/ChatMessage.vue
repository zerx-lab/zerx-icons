<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/chat-message.css";
import { chatMessageAttrs, chatMessageBehavior, chatMessageHasMeta } from "@zerx-ui/core/chat-message";
import type { VNode } from "vue";
import { hasContent, useBehavior } from "./adapter.ts";
import { chatMessageProps } from "./chat-message.props.ts";
import FileThumbnail from "./FileThumbnail.vue";

const props = defineProps(chatMessageProps);
const slots = defineSlots<{ default?(): VNode[]; time?(): VNode[]; actions?(): VNode[] }>();

const message = useBehavior(chatMessageBehavior, () => ({ animateEntrance: props.animateEntrance }));

/** 插槽的内容只在渲染时看得到,模板里每次渲染取一次。 */
function parts() {
  const actions = hasContent(slots.actions?.());
  const time = props.from === "user" && (Boolean(props.time) || hasContent(slots.time?.()));
  return { body: hasContent(slots.default?.()), actions, time, meta: chatMessageHasMeta({ from: props.from, time, actions }) };
}
</script>

<template>
  <div v-bind="chatMessageAttrs(props)" :ref="message.ref">
    <div v-if="props.files && props.files.length > 0" data-part="attachments">
      <FileThumbnail v-for="(file, index) in props.files" :key="index" :file="file" :size="props.thumbnailSize" />
    </div>
    <template v-for="(shown, index) in [parts()]" :key="index">
      <div v-if="shown.body" data-part="body" dir="auto"><slot /></div>
      <div v-if="shown.meta" data-part="meta">
        <span v-if="shown.time" data-part="time"><slot name="time">{{ props.time }}</slot></span>
        <div v-if="shown.actions" data-part="actions"><slot name="actions" /></div>
      </div>
    </template>
  </div>
</template>
