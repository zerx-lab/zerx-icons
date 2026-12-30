<script setup lang="ts">
import { Calendar } from "@zerx-ui/vue";

const weekdays = { dayOfWeek: [1, 2, 3, 4, 5] };
</script>

<template>
  <Calendar :available="weekdays" />
</template>
