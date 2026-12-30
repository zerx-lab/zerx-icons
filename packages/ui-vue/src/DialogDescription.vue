<script setup lang="ts">
import { dialogDescriptionAttrs } from "@zerx-ui/core/dialog";
import { useDialog } from "./dialog.props.ts";

defineSlots<{ default?(): unknown }>();
const { ids } = useDialog();
</script>

<template>
  <p v-bind="dialogDescriptionAttrs({ ids })"><slot /></p>
</template>
