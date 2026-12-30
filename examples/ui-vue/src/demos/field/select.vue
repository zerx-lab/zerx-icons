<script setup lang="ts">
import {
  Field,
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
  <div style="width: 384px; max-width: 100%">
    <Field>
      <FieldLabel :html-for="id">Department</FieldLabel>
      <Select>
        <SelectTrigger :id="id" placeholder="Choose a department" style="width: 100%" />
        <SelectContent>
          <SelectItem value="design" label="Design" />
          <SelectItem value="engineering" label="Engineering" />
          <SelectItem value="research" label="Research" />
        </SelectContent>
      </Select>
      <FieldDescription>Where you spend most of your week.</FieldDescription>
    </Field>
  </div>
</template>
