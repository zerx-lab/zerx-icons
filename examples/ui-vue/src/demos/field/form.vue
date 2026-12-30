<script setup lang="ts">
import {
  Button,
  Checkbox,
  Field,
  FieldContent,
  FieldDescription,
  FieldError,
  FieldGroup,
  FieldLabel,
  FieldLegend,
  FieldSet,
  Input,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  Textarea,
} from "@zerx-ui/vue";
import { ref, useId } from "vue";

const stages = ["Pre-seed", "Seed", "Series A", "Series B", "Series C+", "Public"];

interface Errors {
  company?: string;
  email?: string;
  agreed?: string;
}

const id = useId();
const company = ref("");
const email = ref("");
const agreed = ref(false);
const errors = ref<Errors>({});
const sent = ref(false);

function submit() {
  const next: Errors = {};
  if (!company.value.trim()) next.company = "Company is required";
  if (!email.value.trim()) next.email = "Work email is required";
  else if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email.value)) next.email = "Enter a valid email address";
  if (!agreed.value) next.agreed = "Required to join the event";
  errors.value = next;
  sent.value = Object.keys(next).length === 0;
}
</script>

<template>
  <form novalidate style="width: 384px; max-width: 100%" @submit.prevent="submit">
    <FieldSet>
      <FieldLegend>Request to join</FieldLegend>
      <FieldDescription>We read every request before the event.</FieldDescription>
      <FieldGroup>
        <Field :invalid="Boolean(errors.company)">
          <FieldLabel :html-for="`${id}-company`">Company *</FieldLabel>
          <Input :id="`${id}-company`" v-model:value="company" :invalid="Boolean(errors.company)" />
          <FieldError>{{ errors.company }}</FieldError>
        </Field>
        <Field :invalid="Boolean(errors.email)">
          <FieldLabel :html-for="`${id}-email`">Work email address *</FieldLabel>
          <Input
            :id="`${id}-email`"
            v-model:value="email"
            type="email"
            placeholder="you@company.com"
            :invalid="Boolean(errors.email)"
          />
          <FieldError>{{ errors.email }}</FieldError>
        </Field>
        <Field>
          <FieldLabel :html-for="`${id}-stage`">What stage is your company at?</FieldLabel>
          <Select>
            <SelectTrigger :id="`${id}-stage`" placeholder="Select an option" style="width: 100%" />
            <SelectContent>
              <SelectItem v-for="stage in stages" :key="stage" :value="stage" :label="stage" />
            </SelectContent>
          </Select>
        </Field>
        <Field orientation="horizontal" :invalid="Boolean(errors.agreed)">
          <Checkbox :id="`${id}-agreed`" v-model:checked="agreed" :invalid="Boolean(errors.agreed)" />
          <FieldContent>
            <FieldLabel :html-for="`${id}-agreed`">I agree to the code of conduct *</FieldLabel>
            <FieldError>{{ errors.agreed }}</FieldError>
          </FieldContent>
        </Field>
        <Field>
          <FieldLabel :html-for="`${id}-more`">Is there anything else you’d like us to know?</FieldLabel>
          <Textarea :id="`${id}-more`" />
        </Field>
      </FieldGroup>
    </FieldSet>
    <Button type="submit" style="width: 100%; margin-top: 24px">Request to Join</Button>
    <FieldDescription v-if="sent" role="status" style="margin-top: 8px; text-align: center">
      Request sent.
    </FieldDescription>
  </form>
</template>
