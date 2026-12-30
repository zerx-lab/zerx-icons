<script setup lang="ts">
import { Select, SelectContent, SelectItem, SelectTrigger } from "@zerx-ui/vue";

const zones = [
  "Honolulu",
  "Anchorage",
  "Los Angeles",
  "Denver",
  "Chicago",
  "New York",
  "São Paulo",
  "London",
  "Berlin",
  "Cairo",
  "Dubai",
  "Mumbai",
  "Bangkok",
  "Singapore",
  "Tokyo",
  "Auckland",
];
</script>

<template>
  <div style="display: flex; justify-content: center; align-items: flex-start; height: 388px">
    <Select>
      <SelectTrigger aria-label="Time zone" placeholder="Select a time zone" style="width: 220px" />
      <SelectContent>
        <SelectItem v-for="zone in zones" :key="zone" :value="zone" :label="zone" />
      </SelectContent>
    </Select>
  </div>
</template>
