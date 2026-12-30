<script setup lang="ts">
import { menuLabelAttrs } from "@zerx-ui/core/menu";
import { inject } from "vue";
import { selectGroupKey } from "./select.props.ts";

defineSlots<{ default?(): unknown }>();

const id = inject(selectGroupKey, undefined);
</script>

<template>
  <div :id="id" v-bind="menuLabelAttrs()"><slot /></div>
</template>
