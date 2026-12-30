<script setup lang="ts">
import { Field, FieldError, FieldLabel, Textarea } from "@zerx-ui/vue";
import { useId } from "vue";

const id = useId();
</script>

<template>
  <div style="width: 384px; max-width: 100%">
    <Field invalid>
      <FieldLabel :html-for="id">Bio</FieldLabel>
      <Textarea :id="id" default-value="Hi" invalid />
      <FieldError>Write at least 20 characters</FieldError>
    </Field>
  </div>
</template>
