<script lang="ts">
  import { Field, FieldDescription, FieldLabel, Textarea } from "@zerx-ui/svelte";

  const id = $props.id();
</script>

<div style="width: 384px; max-width: 100%">
  <Field>
    <FieldLabel for={id}>Feedback</FieldLabel>
    <Textarea {id} placeholder="What worked, what didn’t?" />
    <FieldDescription>It grows with your text.</FieldDescription>
  </Field>
</div>
