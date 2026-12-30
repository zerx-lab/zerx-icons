<script setup lang="ts">
/** 可选行的勾。 */
import { menuCheckPath } from "@zerx-ui/core/menu";
</script>

<template>
  <span data-part="check" aria-hidden="true">
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
      <path :d="menuCheckPath" pathLength="1" />
    </svg>
  </span>
</template>
