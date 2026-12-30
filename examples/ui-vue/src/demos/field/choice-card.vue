<script setup lang="ts">
import {
  Checkbox,
  Field,
  FieldContent,
  FieldDescription,
  FieldGroup,
  FieldLabel,
  FieldTitle,
} from "@zerx-ui/vue";
import { useId } from "vue";

const id = useId();
const options = [
  { value: "kubernetes", title: "Kubernetes", description: "Run GPU workloads on a K8s cluster.", checked: true },
  { value: "vm", title: "Virtual machine", description: "Access a cluster to run GPU workloads.", checked: false },
];
</script>

<template>
  <div style="width: 384px; max-width: 100%">
    <FieldGroup>
      <FieldLabel v-for="option in options" :key="option.value" :html-for="`${id}-${option.value}`">
        <Field orientation="horizontal">
          <FieldContent>
            <FieldTitle>{{ option.title }}</FieldTitle>
            <FieldDescription>{{ option.description }}</FieldDescription>
          </FieldContent>
          <Checkbox :id="`${id}-${option.value}`" :default-checked="option.checked" />
        </Field>
      </FieldLabel>
    </FieldGroup>
  </div>
</template>
