<script setup lang="ts">
import { Field, FieldError, FieldLabel, Input } from "@zerx-ui/vue";
import { useId } from "vue";

const id = useId();
</script>

<template>
  <div style="width: 320px; max-width: 100%">
    <Field invalid>
      <FieldLabel :html-for="id">Work email address</FieldLabel>
      <Input :id="id" type="email" default-value="ada@anthropic" invalid />
      <FieldError>Enter a valid email address</FieldError>
    </Field>
  </div>
</template>
