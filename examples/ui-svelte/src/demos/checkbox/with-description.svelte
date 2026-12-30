<script lang="ts">
  import { Checkbox, Field, FieldContent, FieldDescription, FieldLabel } from "@zerx-ui/svelte";

  const id = $props.id();
</script>

<Field orientation="horizontal" style="width: 320px">
  <Checkbox {id} defaultChecked />
  <FieldContent>
    <FieldLabel for={id}>Weekly digest</FieldLabel>
    <FieldDescription>A short summary every Monday.</FieldDescription>
  </FieldContent>
</Field>
