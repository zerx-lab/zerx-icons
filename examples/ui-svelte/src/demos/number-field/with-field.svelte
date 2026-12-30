<script lang="ts">
  import { Field, FieldDescription, FieldLabel, NumberField } from "@zerx-ui/svelte";

  const id = $props.id();
</script>

<div style="width: 176px">
  <Field>
    <FieldLabel for={id}>Seats</FieldLabel>
    <NumberField {id} defaultValue={5} min={1} max={50} />
    <FieldDescription>One seat per person who edits.</FieldDescription>
  </Field>
</div>
