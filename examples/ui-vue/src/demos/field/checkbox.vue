<script setup lang="ts">
import {
  Checkbox,
  Field,
  FieldContent,
  FieldDescription,
  FieldLabel,
  FieldLegend,
  FieldSet,
} from "@zerx-ui/vue";
import { useId } from "vue";

const id = useId();
</script>

<template>
  <div style="width: 384px; max-width: 100%">
    <FieldSet>
      <FieldLegend variant="label">Notify me about</FieldLegend>
      <Field orientation="horizontal">
        <Checkbox :id="`${id}-replies`" default-checked />
        <FieldLabel :html-for="`${id}-replies`">Replies to my comments</FieldLabel>
      </Field>
      <Field orientation="horizontal">
        <Checkbox :id="`${id}-mentions`" />
        <FieldContent>
          <FieldLabel :html-for="`${id}-mentions`">Mentions</FieldLabel>
          <FieldDescription>Only from people in your workspace.</FieldDescription>
        </FieldContent>
      </Field>
    </FieldSet>
  </div>
</template>
