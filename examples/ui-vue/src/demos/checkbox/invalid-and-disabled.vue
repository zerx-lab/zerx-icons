<script setup lang="ts">
import { Checkbox, Field, FieldContent, FieldError, FieldLabel } from "@zerx-ui/vue";
import { useId } from "vue";

const rules = useId();
const required = useId();
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 20px; width: 320px">
    <Field orientation="horizontal" invalid>
      <Checkbox :id="rules" invalid />
      <FieldContent>
        <FieldLabel :html-for="rules">I accept the community rules</FieldLabel>
        <FieldError>Accept the rules to continue</FieldError>
      </FieldContent>
    </Field>
    <Field orientation="horizontal">
      <Checkbox :id="required" default-checked disabled />
      <FieldLabel :html-for="required">Required by your workspace</FieldLabel>
    </Field>
  </div>
</template>
