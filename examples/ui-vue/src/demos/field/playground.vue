<script setup lang="ts">
import { Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel, Input } from "@zerx-ui/vue";
import { useId } from "vue";

const props = withDefaults(
  defineProps<{ orientation?: "vertical" | "horizontal" | "responsive"; invalid?: boolean }>(),
  { orientation: "vertical" },
);
const id = useId();
</script>

<template>
  <div style="width: 448px; max-width: 100%">
    <FieldGroup>
      <Field :orientation="props.orientation" :invalid="props.invalid">
        <template v-if="props.orientation === 'vertical'">
          <FieldLabel :html-for="id">Username</FieldLabel>
          <Input :id="id" placeholder="ada" :invalid="props.invalid" />
          <FieldDescription>Choose a unique username for your account.</FieldDescription>
          <FieldError v-if="props.invalid">That username is taken</FieldError>
        </template>
        <template v-else>
          <FieldContent>
            <FieldLabel :html-for="id">Username</FieldLabel>
            <FieldDescription>Choose a unique username for your account.</FieldDescription>
            <FieldError v-if="props.invalid">That username is taken</FieldError>
          </FieldContent>
          <Input :id="id" placeholder="ada" :invalid="props.invalid" style="width: 176px" />
        </template>
      </Field>
    </FieldGroup>
  </div>
</template>
