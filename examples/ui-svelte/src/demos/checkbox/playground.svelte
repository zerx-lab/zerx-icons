<script lang="ts">
  import { Checkbox, Field, FieldLabel } from "@zerx-ui/svelte";

  let {
    indeterminate,
    disabled,
    invalid,
  }: {
    indeterminate?: boolean;
    disabled?: boolean;
    invalid?: boolean;
  } = $props();

  const id = $props.id();
</script>

<Field orientation="horizontal" invalid={invalid || undefined} style="width: fit-content">
  <Checkbox
    {id}
    indeterminate={indeterminate || undefined}
    disabled={disabled || undefined}
    invalid={invalid || undefined}
  />
  <FieldLabel for={id}>Remember this device</FieldLabel>
</Field>
