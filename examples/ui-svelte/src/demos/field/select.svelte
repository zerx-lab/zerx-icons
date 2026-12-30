<script lang="ts">
  import {
    Field,
    FieldDescription,
    FieldLabel,
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
  } from "@zerx-ui/svelte";

  const id = $props.id();
</script>

<div style="width: 384px; max-width: 100%">
  <Field>
    <FieldLabel for={id}>Department</FieldLabel>
    <Select>
      <SelectTrigger {id} placeholder="Choose a department" style="width: 100%" />
      <SelectContent>
        <SelectItem value="design" label="Design" />
        <SelectItem value="engineering" label="Engineering" />
        <SelectItem value="research" label="Research" />
      </SelectContent>
    </Select>
    <FieldDescription>Where you spend most of your week.</FieldDescription>
  </Field>
</div>
