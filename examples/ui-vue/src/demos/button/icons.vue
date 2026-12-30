<script setup lang="ts">
import { Button } from "@zerx-ui/vue";

const plus = "M12 5v14M5 12h14";
const arrow = "M5 12h14M13 6l6 6-6 6";
const search = "M17 10.5a6.5 6.5 0 1 1-13 0 6.5 6.5 0 0 1 13 0zM15.2 15.2L20 20";
</script>

<template>
  <div style="display: flex; flex-wrap: wrap; gap: 8px">
    <Button>
      <template #leadingIcon>
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <path :d="plus" />
        </svg>
      </template>
      Add item
    </Button>
    <Button variant="secondary">
      Continue
      <template #trailingIcon>
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <path :d="arrow" />
        </svg>
      </template>
    </Button>
    <Button variant="tertiary">
      <template #leadingIcon>
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <path :d="search" />
        </svg>
      </template>
      Filter
      <template #trailingIcon>
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <path :d="arrow" />
        </svg>
      </template>
    </Button>
  </div>
</template>
