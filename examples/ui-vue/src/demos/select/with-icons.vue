<script setup lang="ts">
import { Select, SelectContent, SelectItem, SelectTrigger } from "@zerx-ui/vue";

const bell = "M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15zM10 21h4";
const options = [
  { value: "email", label: "Email", path: "M4 6h16v12H4zM4 7l8 6 8-6" },
  { value: "push", label: "Push", path: "M8 3h8v18H8zM11 18h2" },
  { value: "app", label: "In app", path: bell },
  { value: "none", label: "Nothing", path: "M5 5l14 14M6 16V11a6 6 0 0 1 9-5.2M18 11v4M10 21h4" },
];
</script>

<template>
  <div style="display: flex; justify-content: center; align-items: flex-start; height: 228px">
    <Select>
      <SelectTrigger aria-label="Notification channel" placeholder="Notify me by" style="width: 200px">
        <template #icon>
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
            <path :d="bell" />
          </svg>
        </template>
      </SelectTrigger>
      <SelectContent>
        <SelectItem v-for="option in options" :key="option.value" :value="option.value" :label="option.label">
          <template #icon>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
              <path :d="option.path" />
            </svg>
          </template>
        </SelectItem>
      </SelectContent>
    </Select>
  </div>
</template>
