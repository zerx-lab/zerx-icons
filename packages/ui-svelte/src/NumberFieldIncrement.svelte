<script lang="ts">
  import type { NumberFieldIncrementProps } from "./number-field";
  import NumberFieldStepper from "./NumberFieldStepper.svelte";

  let { ref = $bindable(), ...rest }: NumberFieldIncrementProps = $props();
</script>

<NumberFieldStepper bind:ref {...rest} direction={1} part="NumberFieldIncrement" />
