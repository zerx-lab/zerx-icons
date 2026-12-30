<script lang="ts">
  import { Field, FieldError, FieldLabel, Textarea } from "@zerx-ui/svelte";

  const id = $props.id();
</script>

<div style="width: 384px; max-width: 100%">
  <Field invalid>
    <FieldLabel for={id}>Bio</FieldLabel>
    <Textarea {id} defaultValue="Hi" invalid />
    <FieldError>Write at least 20 characters</FieldError>
  </Field>
</div>
