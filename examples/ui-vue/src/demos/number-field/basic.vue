<script setup lang="ts">
import { NumberField } from "@zerx-ui/vue";
</script>

<template>
  <div style="width: 176px">
    <NumberField :default-value="3" :min="1" aria-label="Seats" />
  </div>
</template>
