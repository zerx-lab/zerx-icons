<script lang="ts">
  import { Button, Field, FieldGroup, FieldLabel, FieldSeparator, Input } from "@zerx-ui/svelte";

  const id = $props.id();
</script>

<div style="width: 384px; max-width: 100%">
  <FieldGroup>
    <Field>
      <FieldLabel for={id}>Work email</FieldLabel>
      <Input {id} type="email" placeholder="you@company.com" />
    </Field>
    <FieldSeparator>Or continue with</FieldSeparator>
    <Button variant="secondary" style="width: 100%">Continue with SSO</Button>
  </FieldGroup>
</div>
