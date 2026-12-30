<script setup lang="ts">
import { messageScrollerItemAttrs } from "@zerx-ui/core/message-scroller";
import { messageScrollerItemProps } from "./message-scroller.props.ts";

const props = defineProps(messageScrollerItemProps);
defineSlots<{ default?(): unknown }>();
</script>

<template>
  <div v-bind="messageScrollerItemAttrs({ anchor: props.anchor })"><slot /></div>
</template>
