<script lang="ts">
  import { Field, FieldError, FieldLabel, Input } from "@zerx-ui/svelte";

  const id = $props.id();
</script>

<div style="width: 320px; max-width: 100%">
  <Field invalid>
    <FieldLabel for={id}>Work email address</FieldLabel>
    <Input {id} type="email" defaultValue="ada@anthropic" invalid />
    <FieldError>Enter a valid email address</FieldError>
  </Field>
</div>
