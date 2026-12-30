<script setup lang="ts">
import { Button, Tooltip } from "@zerx-ui/vue";
</script>

<template>
  <div style="display: flex; gap: 8px">
    <Tooltip content="Search" shortcut="mod+k">
      <Button variant="secondary">Search</Button>
    </Tooltip>
    <Tooltip content="Open file" shortcut="⇧⌘O">
      <Button variant="secondary">Open</Button>
    </Tooltip>
  </div>
</template>
