<script setup lang="ts">
import { RadioGroup, RadioItem } from "@zerx-ui/vue";
</script>

<template>
  <RadioGroup aria-label="Digest frequency" default-value="daily">
    <RadioItem value="daily" label="Daily" />
    <RadioItem value="weekly" label="Weekly" />
    <RadioItem value="monthly" label="Monthly" />
  </RadioGroup>
</template>
