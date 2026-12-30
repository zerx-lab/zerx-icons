<script setup lang="ts">
import { todayDate } from "@zerx-ui/core/date";
import { DatePicker } from "@zerx-ui/vue";
</script>

<template>
  <DatePicker variant="ghost" aria-label="Event" :default-value="todayDate()" :default-time-range="{ start: '11:00', end: '12:45' }" />
</template>
