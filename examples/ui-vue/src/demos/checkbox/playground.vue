<script setup lang="ts">
import { Checkbox, Field, FieldLabel } from "@zerx-ui/vue";
import { useId } from "vue";

const props = defineProps<{
  indeterminate?: boolean;
  disabled?: boolean;
  invalid?: boolean;
}>();
const id = useId();
</script>

<template>
  <Field orientation="horizontal" :invalid="props.invalid" style="width: fit-content">
    <Checkbox :id="id" :indeterminate="props.indeterminate" :disabled="props.disabled" :invalid="props.invalid" />
    <FieldLabel :html-for="id">Remember this device</FieldLabel>
  </Field>
</template>
