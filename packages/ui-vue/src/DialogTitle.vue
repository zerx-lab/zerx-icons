<script setup lang="ts">
import { dialogTitleAttrs } from "@zerx-ui/core/dialog";
import { useDialog } from "./dialog.props.ts";

defineSlots<{ default?(): unknown }>();
const { ids } = useDialog();
</script>

<template>
  <h2 v-bind="dialogTitleAttrs({ ids })"><slot /></h2>
</template>
