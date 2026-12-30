<script lang="ts">
  import { NumberField } from "@zerx-ui/svelte";

  let {
    size = "default",
    min = 0,
    max = 100,
    step = 1,
    steppers = true,
    invalid = false,
    disabled = false,
    readOnly = false,
  }: {
    size?: "default" | "compact";
    min?: number;
    max?: number;
    step?: number;
    steppers?: boolean;
    invalid?: boolean;
    disabled?: boolean;
    readOnly?: boolean;
  } = $props();
</script>

<div style="width: 176px">
  <NumberField {size} defaultValue={10} {min} {max} {step} {steppers} {invalid} {disabled} {readOnly} ariaLabel="Value" />
</div>
