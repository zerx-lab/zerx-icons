<script lang="ts">
  import type { ComboboxInputProps } from "./combobox";
  import ComboboxField from "./ComboboxField.svelte";

  let { ref = $bindable(), ...rest }: ComboboxInputProps = $props();
</script>

<ComboboxField bind:ref {...rest} chips={false} />
