<script setup lang="ts">
import { NumberField } from "@zerx-ui/vue";
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 12px; width: 176px">
    <NumberField :default-value="24" :min="0" :format="{ style: 'currency', currency: 'USD' }" aria-label="Price" />
    <NumberField :default-value="0.25" :min="0" :max="1" :format="{ style: 'percent' }" aria-label="Opacity" />
    <NumberField
      :default-value="200"
      :min="0"
      :step="50"
      :format="{ style: 'unit', unit: 'millisecond' }"
      aria-label="Duration"
    />
  </div>
</template>
