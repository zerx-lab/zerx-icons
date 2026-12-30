<script setup lang="ts">
import { addDays, todayDate } from "@zerx-ui/core/date";
import { DatePicker } from "@zerx-ui/vue";

const today = todayDate();
const booked = [3, 4, 5, 11, 12].map((offset) => addDays(today, offset));
</script>

<template>
  <DatePicker mode="range" aria-label="Stay" placeholder="Check in → check out" :booked="booked" :disabled-days="{ before: today }" />
</template>
