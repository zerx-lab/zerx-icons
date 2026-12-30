<script setup lang="ts">
import {
  Field,
  FieldContent,
  FieldDescription,
  FieldLabel,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
} from "@zerx-ui/vue";
import { useId } from "vue";

const id = useId();
</script>

<template>
  <div style="width: 448px; max-width: 100%">
    <Field orientation="horizontal">
      <FieldContent>
        <FieldLabel :html-for="id">Language</FieldLabel>
        <FieldDescription>Used across the app and in emails.</FieldDescription>
      </FieldContent>
      <Select default-value="en">
        <SelectTrigger :id="id" />
        <SelectContent>
          <SelectItem value="en" label="English" />
          <SelectItem value="fr" label="Français" />
        </SelectContent>
      </Select>
    </Field>
  </div>
</template>
