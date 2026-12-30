<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/field.css";
import { fieldAttrs, fieldBehavior } from "@zerx-ui/core/field";
import { useBehavior } from "./adapter.ts";
import { fieldProps } from "./field.props.ts";

const props = defineProps(fieldProps);
defineSlots<{ default?(): unknown }>();

const NONE = {};
const field = useBehavior(fieldBehavior, () => NONE);
</script>

<template>
  <div v-bind="fieldAttrs(props)" :ref="field.ref"><slot /></div>
</template>
