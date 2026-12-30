<script setup lang="ts">
import { Calendar, type DayDetail } from "@zerx-ui/vue";

/** A stable fake nightly rate for any date. */
function price(date: string): DayDetail {
  const [year = 0, month = 1, day = 1] = date.split("-").map(Number);
  const hash = ((year * 400 + (month - 1) * 32 + day) * 2654435761) % 2 ** 32;
  const value = 99 + ((hash >>> 8) % 10) * 10;
  return { text: `$${value}`, tone: value <= 119 ? "success" : "muted" };
}
</script>

<template>
  <Calendar :cell-size="56" :day-detail="price" />
</template>
