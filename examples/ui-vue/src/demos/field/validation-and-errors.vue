<script setup lang="ts">
import { Field, FieldError, FieldLabel, Input } from "@zerx-ui/vue";
import { useId } from "vue";

const id = useId();
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 16px; width: 384px; max-width: 100%">
    <Field invalid>
      <FieldLabel :html-for="id">Work email address</FieldLabel>
      <Input :id="id" type="email" default-value="ada@anthropic" invalid />
      <FieldError>Enter a valid email address</FieldError>
    </Field>
    <FieldError :errors="[{ message: 'At least 8 characters' }, { message: 'One number' }]" />
  </div>
</template>
