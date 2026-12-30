<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/input-group.css";
import { inputGroupAttrs, inputGroupBehavior } from "@zerx-ui/core/input-group";
import { provide } from "vue";
import { useBehavior } from "./adapter.ts";
import { inputGroupKey, inputGroupProps } from "./input-group.props.ts";

const props = defineProps(inputGroupProps);
defineSlots<{ default?(): unknown }>();

provide(inputGroupKey, true);
const NONE = {};
const group = useBehavior(inputGroupBehavior, () => NONE);
</script>

<template>
  <div v-bind="inputGroupAttrs(props)" :ref="group.ref"><slot /></div>
</template>
