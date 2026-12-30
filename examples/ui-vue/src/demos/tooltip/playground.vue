<script setup lang="ts">
import { Button, Tooltip } from "@zerx-ui/vue";

const props = withDefaults(
  defineProps<{
    content?: string;
    shortcut?: string;
    side?: "top" | "right" | "bottom" | "left";
    sideOffset?: number;
    delayDuration?: number;
    followCursor?: "none" | "x" | "y";
    hoverable?: boolean;
  }>(),
  {
    content: "Save your changes",
    shortcut: "",
    side: "top",
    sideOffset: 8,
    delayDuration: 200,
    followCursor: "none",
    hoverable: true,
  },
);
</script>

<template>
  <Tooltip
    :content="props.content"
    :shortcut="props.shortcut"
    :side="props.side"
    :side-offset="props.sideOffset"
    :delay-duration="props.delayDuration"
    :follow-cursor="props.followCursor === 'none' ? undefined : props.followCursor"
    :hoverable="props.hoverable"
  >
    <Button variant="secondary">Hover me</Button>
  </Tooltip>
</template>
