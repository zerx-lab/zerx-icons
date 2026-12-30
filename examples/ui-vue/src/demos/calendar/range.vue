<script setup lang="ts">
import { addDays, todayDate } from "@zerx-ui/core/date";
import { Calendar } from "@zerx-ui/vue";

const today = todayDate();
const value = { from: addDays(today, 2), to: addDays(today, 8) };
</script>

<template>
  <Calendar mode="range" :number-of-months="2" :default-value="value" />
</template>
