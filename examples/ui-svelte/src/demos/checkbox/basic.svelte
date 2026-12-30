<script lang="ts">
  import { Checkbox, Field, FieldLabel } from "@zerx-ui/svelte";

  const id = $props.id();
</script>

<Field orientation="horizontal" style="width: fit-content">
  <Checkbox {id} />
  <FieldLabel for={id}>Remember this device</FieldLabel>
</Field>
