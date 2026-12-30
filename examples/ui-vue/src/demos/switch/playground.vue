<script setup lang="ts">
import { Switch } from "@zerx-ui/vue";

const props = withDefaults(defineProps<{ label?: string; disabled?: boolean }>(), { label: "Sync in background" });
</script>

<template>
  <Switch :label="props.label" :disabled="props.disabled" />
</template>
