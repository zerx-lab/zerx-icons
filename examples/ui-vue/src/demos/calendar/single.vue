<script setup lang="ts">
import { todayDate } from "@zerx-ui/core/date";
import { Calendar } from "@zerx-ui/vue";
</script>

<template>
  <Calendar :default-value="todayDate()" />
</template>
