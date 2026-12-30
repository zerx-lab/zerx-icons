<script setup lang="ts">
import { RadioGroup, RadioItem } from "@zerx-ui/vue";

const props = withDefaults(defineProps<{ size?: "default" | "compact" }>(), { size: "default" });
</script>

<template>
  <RadioGroup
    aria-label="Digest frequency"
    default-value="daily"
    :size="props.size === 'default' ? undefined : props.size"
  >
    <RadioItem value="daily" label="Daily" />
    <RadioItem value="weekly" label="Weekly" />
    <RadioItem value="monthly" label="Monthly" />
  </RadioGroup>
</template>
