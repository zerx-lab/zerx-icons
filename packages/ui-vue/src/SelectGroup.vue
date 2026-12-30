<script setup lang="ts">
import { selectGroupAttrs } from "@zerx-ui/core/select";
import { provide, useId } from "vue";
import { selectGroupKey } from "./select.props.ts";

defineSlots<{ default?(): unknown }>();

const id = useId();
provide(selectGroupKey, id);
</script>

<template>
  <div v-bind="selectGroupAttrs(id)">
    <slot />
  </div>
</template>
