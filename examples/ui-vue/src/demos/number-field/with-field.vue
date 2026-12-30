<script setup lang="ts">
import { Field, FieldDescription, FieldLabel, NumberField } from "@zerx-ui/vue";
import { useId } from "vue";

const id = useId();
</script>

<template>
  <div style="width: 176px">
    <Field>
      <FieldLabel :html-for="id">Seats</FieldLabel>
      <NumberField :id="id" :default-value="5" :min="1" :max="50" />
      <FieldDescription>One seat per person who edits.</FieldDescription>
    </Field>
  </div>
</template>
