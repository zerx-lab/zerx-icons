<script setup lang="ts">
import { addDays, todayDate } from "@zerx-ui/core/date";
import { Calendar } from "@zerx-ui/vue";

const today = todayDate();
const booked = [4, 5, 6, 12, 19, 20].map((offset) => addDays(today, offset));
</script>

<template>
  <Calendar mode="range" :booked="booked" :disabled="{ before: today }" />
</template>
