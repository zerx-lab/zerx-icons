<script setup lang="ts">
import { toolbarSeparatorAttrs } from "@zerx-ui/core/toolbar";
import { useToolbar } from "./toolbar.props.ts";

const toolbar = useToolbar();
</script>

<template>
  <div v-bind="toolbarSeparatorAttrs({ orientation: toolbar.orientation() })"></div>
</template>
