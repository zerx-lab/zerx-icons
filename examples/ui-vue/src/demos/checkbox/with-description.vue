<script setup lang="ts">
import { Checkbox, Field, FieldContent, FieldDescription, FieldLabel } from "@zerx-ui/vue";
import { useId } from "vue";

const id = useId();
</script>

<template>
  <Field orientation="horizontal" style="width: 320px">
    <Checkbox :id="id" default-checked />
    <FieldContent>
      <FieldLabel :html-for="id">Weekly digest</FieldLabel>
      <FieldDescription>A short summary every Monday.</FieldDescription>
    </FieldContent>
  </Field>
</template>
