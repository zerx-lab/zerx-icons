<script setup lang="ts">
import { messageScrollerContentAttrs, messageScrollerContentBehavior } from "@zerx-ui/core/message-scroller";
import { useBehavior } from "./adapter.ts";
import { messageScrollerContentProps } from "./message-scroller.props.ts";

const props = defineProps(messageScrollerContentProps);
defineSlots<{ default?(): unknown }>();

const NONE = {};
const content = useBehavior(messageScrollerContentBehavior, () => NONE);
</script>

<template>
  <div v-bind="messageScrollerContentAttrs({ busy: props.busy })" :ref="content.ref"><slot /></div>
</template>
