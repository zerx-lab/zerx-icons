<script lang="ts">
  import { Field, FieldDescription, FieldLabel, Input } from "@zerx-ui/svelte";

  const id = $props.id();
</script>

<div style="width: 320px; max-width: 100%">
  <Field>
    <FieldLabel for={id}>Username</FieldLabel>
    <Input {id} placeholder="ada" />
    <FieldDescription>Choose a unique username for your account.</FieldDescription>
  </Field>
</div>
