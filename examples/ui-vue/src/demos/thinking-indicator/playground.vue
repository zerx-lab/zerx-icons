<script setup lang="ts">
import { ThinkingIndicator } from "@zerx-ui/vue";

const props = withDefaults(defineProps<{ showIcon?: boolean }>(), { showIcon: true });
</script>

<template>
  <ThinkingIndicator :show-icon="props.showIcon" />
</template>
