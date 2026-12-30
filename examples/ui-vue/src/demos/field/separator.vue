<script setup lang="ts">
import { Button, Field, FieldGroup, FieldLabel, FieldSeparator, Input } from "@zerx-ui/vue";
import { useId } from "vue";

const id = useId();
</script>

<template>
  <div style="width: 384px; max-width: 100%">
    <FieldGroup>
      <Field>
        <FieldLabel :html-for="id">Work email</FieldLabel>
        <Input :id="id" type="email" placeholder="you@company.com" />
      </Field>
      <FieldSeparator>Or continue with</FieldSeparator>
      <Button variant="secondary" style="width: 100%">Continue with SSO</Button>
    </FieldGroup>
  </div>
</template>
