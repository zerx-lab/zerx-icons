<script setup lang="ts">
import { Button, Tooltip, tooltipRichAttrs } from "@zerx-ui/vue";
</script>

<template>
  <Tooltip>
    <Button variant="secondary">Status</Button>
    <template #content>
      <span v-bind="tooltipRichAttrs()">
        <span>Sync paused</span>
        <span>Resumes when you are back online.</span>
      </span>
    </template>
  </Tooltip>
</template>
