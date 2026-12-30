<script setup lang="ts">
import { AccordionContent, AccordionGroup, AccordionItem, AccordionTrigger } from "@zerx-ui/vue";
</script>

<template>
  <AccordionGroup type="multiple" :default-value="['general', 'editor']">
    <AccordionItem value="general">
      <AccordionTrigger>General</AccordionTrigger>
      <AccordionContent>Language, time zone and the page that opens at launch.</AccordionContent>
    </AccordionItem>
    <AccordionItem value="editor">
      <AccordionTrigger>Editor</AccordionTrigger>
      <AccordionContent>Font size, line width and whether spelling is checked as you type.</AccordionContent>
    </AccordionItem>
    <AccordionItem value="advanced">
      <AccordionTrigger>Advanced</AccordionTrigger>
      <AccordionContent>Developer tools, experimental features and local cache controls.</AccordionContent>
    </AccordionItem>
  </AccordionGroup>
</template>
