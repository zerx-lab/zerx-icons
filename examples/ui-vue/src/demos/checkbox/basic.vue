<script setup lang="ts">
import { Checkbox, Field, FieldLabel } from "@zerx-ui/vue";
import { useId } from "vue";

const id = useId();
</script>

<template>
  <Field orientation="horizontal" style="width: fit-content">
    <Checkbox :id="id" />
    <FieldLabel :html-for="id">Remember this device</FieldLabel>
  </Field>
</template>
