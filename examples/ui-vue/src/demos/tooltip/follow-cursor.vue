<script setup lang="ts">
import { Button, Tooltip } from "@zerx-ui/vue";
</script>

<template>
  <div style="display: flex; flex-wrap: wrap; align-items: flex-start; gap: 32px">
    <Tooltip content="Follows along x" follow-cursor="x">
      <Button variant="tertiary" style="width: 280px; height: 64px">Wide area</Button>
    </Tooltip>
    <Tooltip content="Follows along y" follow-cursor="y" side="right">
      <Button variant="tertiary" style="width: 96px; height: 180px">Tall area</Button>
    </Tooltip>
  </div>
</template>
