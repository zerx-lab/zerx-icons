<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/message-scroller.css";
import { messageScrollerAttrs, messageScrollerBehavior, messageScrollerViewportAttrs } from "@zerx-ui/core/message-scroller";
import { provide, shallowRef } from "vue";
import { useBehavior } from "./adapter.ts";
import { atEndKey, messageScrollerProps, type MessageScrollerHandle } from "./message-scroller.props.ts";

const props = defineProps(messageScrollerProps);
const emit = defineEmits<{ atEndChange: [atEnd: boolean] }>();
defineSlots<{ default?(): unknown }>();

const atEnd = shallowRef(true);
provide(atEndKey, atEnd);

const scroller = useBehavior(messageScrollerBehavior, () => ({
  autoScroll: props.autoScroll,
  peek: props.peek,
  onAtEndChange: (next: boolean) => {
    atEnd.value = next;
    emit("atEndChange", next);
  },
}));
defineExpose<MessageScrollerHandle>({ scrollToEnd: () => scroller.handle()?.scrollToEnd() });
</script>

<template>
  <div v-bind="messageScrollerAttrs()" :ref="scroller.ref">
    <div v-bind="messageScrollerViewportAttrs({ label: props.label })">
      <slot />
      <div data-part="spacer" aria-hidden="true"></div>
    </div>
  </div>
</template>
