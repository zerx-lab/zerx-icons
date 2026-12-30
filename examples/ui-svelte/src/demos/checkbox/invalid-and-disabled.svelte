<script lang="ts">
  import { Checkbox, Field, FieldContent, FieldError, FieldLabel } from "@zerx-ui/svelte";

  const uid = $props.id();
  const rules = `${uid}-rules`;
  const required = `${uid}-required`;
</script>

<div style="display: flex; flex-direction: column; gap: 20px; width: 320px">
  <Field orientation="horizontal" invalid>
    <Checkbox id={rules} invalid />
    <FieldContent>
      <FieldLabel for={rules}>I accept the community rules</FieldLabel>
      <FieldError>Accept the rules to continue</FieldError>
    </FieldContent>
  </Field>
  <Field orientation="horizontal">
    <Checkbox id={required} defaultChecked disabled />
    <FieldLabel for={required}>Required by your workspace</FieldLabel>
  </Field>
</div>
