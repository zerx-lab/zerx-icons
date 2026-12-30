<script lang="ts">
  import type { ComboboxChipsProps } from "./combobox";
  import ComboboxField from "./ComboboxField.svelte";

  let { ref = $bindable(), ...rest }: ComboboxChipsProps = $props();
</script>

<ComboboxField bind:ref {...rest} chips={true} />
