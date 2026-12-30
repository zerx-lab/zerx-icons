<script setup lang="ts">
import { Field, FieldDescription, FieldLabel, Textarea } from "@zerx-ui/vue";
import { useId } from "vue";

const id = useId();
</script>

<template>
  <div style="width: 384px; max-width: 100%">
    <Field>
      <FieldLabel :html-for="id">Feedback</FieldLabel>
      <Textarea :id="id" placeholder="What worked, what didn’t?" />
      <FieldDescription>It grows with your text.</FieldDescription>
    </Field>
  </div>
</template>
