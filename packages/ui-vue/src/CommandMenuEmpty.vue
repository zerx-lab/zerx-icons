<script setup lang="ts">
import { commandMenuEmptyAttrs } from "@zerx-ui/core/command-menu";
import { useCommandMenu } from "./command-menu.props.ts";

defineSlots<{ default?(): unknown }>();

const menu = useCommandMenu();
</script>

<template>
  <div v-bind="commandMenuEmptyAttrs()">
    <slot v-if="menu.sections().length === 0" />
  </div>
</template>
