<script setup lang="ts">
import { ColorPicker } from "@zerx-ui/vue";
import { shallowRef } from "vue";

const value = shallowRef("#6B97FF");
</script>

<template>
  <div style="display: flex; flex-direction: column; align-items: center; gap: 12px">
    <ColorPicker v-model:value="value" />
    <p style="margin: 0">
      Current: <code>{{ value }}</code>
    </p>
  </div>
</template>
