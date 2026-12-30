<script lang="ts">
  import type { AccordionGroupProps } from "./accordion";
  import AccordionRoot from "./AccordionRoot.svelte";

  let { value = $bindable(), ref = $bindable(), ...props }: AccordionGroupProps = $props();
</script>

<AccordionRoot {...props} group bind:value bind:ref />
