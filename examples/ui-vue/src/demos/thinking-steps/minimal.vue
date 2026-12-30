<script setup lang="ts">
import { ThinkingStep, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader } from "@zerx-ui/vue";
</script>

<template>
  <ThinkingSteps>
    <ThinkingStepsHeader />
    <ThinkingStepsContent>
      <ThinkingStep label="Ran a command" :show-icon="false" />
      <ThinkingStep label="Done" :show-icon="false" is-last />
    </ThinkingStepsContent>
  </ThinkingSteps>
</template>
