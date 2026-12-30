<script setup lang="ts">
import { Button, Tooltip } from "@zerx-ui/vue";
</script>

<template>
  <div style="display: flex; gap: 8px">
    <Tooltip content="Opens at once" :delay-duration="0">
      <Button variant="secondary">No delay</Button>
    </Tooltip>
    <Tooltip content="Opens after half a second" :delay-duration="500">
      <Button variant="secondary">500ms</Button>
    </Tooltip>
  </div>
</template>
