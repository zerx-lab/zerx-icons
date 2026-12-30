<script setup lang="ts">
import { AccordionContent, AccordionGroup, AccordionItem, AccordionTrigger } from "@zerx-ui/vue";

const props = withDefaults(
  defineProps<{ type?: "single" | "multiple"; collapsible?: boolean; highlight?: "item" | "trigger" }>(),
  { type: "single", collapsible: true, highlight: "item" },
);
</script>

<template>
  <!-- 换展开方式时重建,让初始展开项重新生效。 -->
  <AccordionGroup
    :key="props.type"
    :type="props.type"
    :collapsible="props.collapsible"
    :highlight="props.highlight"
    :default-value="props.type === 'single' ? 'overview' : ['overview']"
  >
    <AccordionItem value="overview">
      <AccordionTrigger>Overview</AccordionTrigger>
      <AccordionContent>What the project does and who it is for.</AccordionContent>
    </AccordionItem>
    <AccordionItem value="members">
      <AccordionTrigger>Members</AccordionTrigger>
      <AccordionContent>Invite people and set what each of them can change.</AccordionContent>
    </AccordionItem>
    <AccordionItem value="archive" disabled>
      <AccordionTrigger>Archive</AccordionTrigger>
      <AccordionContent>Archived projects are read only.</AccordionContent>
    </AccordionItem>
  </AccordionGroup>
</template>
