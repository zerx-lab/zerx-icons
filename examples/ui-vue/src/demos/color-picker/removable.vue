<script setup lang="ts">
import { Button, ColorPickerPopover } from "@zerx-ui/vue";
import { shallowRef } from "vue";

const color = shallowRef<string | null>("#6B97FF");
</script>

<template>
  <Button v-if="color === null" variant="ghost" style="border: 1px dashed var(--zx-border)" @click="color = '#6B97FF'">
    + Add fill
  </Button>
  <ColorPickerPopover
    v-else
    :value="color"
    trigger-label="Fill"
    trigger-show-remove
    @value-change="color = $event"
    @trigger-remove="color = null"
  />
</template>
