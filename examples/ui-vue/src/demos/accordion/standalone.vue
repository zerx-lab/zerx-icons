<script setup lang="ts">
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "@zerx-ui/vue";
</script>

<template>
  <Accordion>
    <AccordionItem value="shipping">
      <AccordionTrigger>Shipping and delivery</AccordionTrigger>
      <AccordionContent>
        Orders placed before 2 pm leave the same day. Standard delivery takes three to five business days.
      </AccordionContent>
    </AccordionItem>
  </Accordion>
</template>
