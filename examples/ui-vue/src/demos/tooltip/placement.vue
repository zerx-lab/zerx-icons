<script setup lang="ts">
import { Button, Tooltip } from "@zerx-ui/vue";

const sides = [
  ["top", "Top"],
  ["right", "Right"],
  ["bottom", "Bottom"],
  ["left", "Left"],
] as const;
</script>

<template>
  <div style="display: flex; flex-wrap: wrap; gap: 8px">
    <Tooltip v-for="[side, label] in sides" :key="side" :content="`On the ${side}`" :side="side">
      <Button variant="tertiary">{{ label }}</Button>
    </Tooltip>
  </div>
</template>
