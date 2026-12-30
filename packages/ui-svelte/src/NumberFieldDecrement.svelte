<script lang="ts">
  import type { NumberFieldDecrementProps } from "./number-field";
  import NumberFieldStepper from "./NumberFieldStepper.svelte";

  let { ref = $bindable(), ...rest }: NumberFieldDecrementProps = $props();
</script>

<NumberFieldStepper bind:ref {...rest} direction={-1} part="NumberFieldDecrement" />
