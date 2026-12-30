<script lang="ts">
  import {
    Field,
    FieldDescription,
    FieldGroup,
    FieldLabel,
    FieldLegend,
    FieldSet,
    Input,
  } from "@zerx-ui/svelte";

  const id = $props.id();
</script>

<div style="width: 384px; max-width: 100%">
  <FieldSet>
    <FieldLegend>Address</FieldLegend>
    <FieldDescription>We need your address to deliver your order.</FieldDescription>
    <FieldGroup>
      <Field>
        <FieldLabel for="{id}-street">Street address</FieldLabel>
        <Input id="{id}-street" placeholder="123 Main St" />
      </Field>
      <div style="display: grid; grid-template-columns: 1fr 1fr; gap: 16px">
        <Field>
          <FieldLabel for="{id}-city">City</FieldLabel>
          <Input id="{id}-city" placeholder="Paris" />
        </Field>
        <Field>
          <FieldLabel for="{id}-postal">Postal code</FieldLabel>
          <Input id="{id}-postal" placeholder="75001" />
        </Field>
      </div>
    </FieldGroup>
  </FieldSet>
</div>
