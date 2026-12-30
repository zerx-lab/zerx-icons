<script setup lang="ts">
import "@zerx-ui/core/styles/field.css";
import { fieldSeparatorAttrs, fieldSeparatorContentAttrs, fieldSeparatorLineAttrs } from "@zerx-ui/core/field";
import type { VNode } from "vue";
import { hasContent } from "./adapter.ts";

const slots = defineSlots<{ default?(): VNode[] }>();
const content = (): boolean => hasContent(slots.default?.());
</script>

<template>
  <div v-bind="fieldSeparatorAttrs({ content: content() })">
    <span v-bind="fieldSeparatorLineAttrs()"></span>
    <span v-if="content()" v-bind="fieldSeparatorContentAttrs()"><slot /></span>
  </div>
</template>
