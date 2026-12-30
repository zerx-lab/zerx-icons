<script setup lang="ts">
import { Field, FieldDescription, FieldLabel, Input } from "@zerx-ui/vue";
import { useId } from "vue";

const id = useId();
</script>

<template>
  <div style="width: 320px; max-width: 100%">
    <Field>
      <FieldLabel :html-for="id">Username</FieldLabel>
      <Input :id="id" placeholder="ada" />
      <FieldDescription>Choose a unique username for your account.</FieldDescription>
    </Field>
  </div>
</template>
