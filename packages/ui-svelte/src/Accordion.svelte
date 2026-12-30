<script lang="ts">
  import type { AccordionProps } from "./accordion";
  import AccordionRoot from "./AccordionRoot.svelte";

  let { value = $bindable(), ref = $bindable(), ...props }: AccordionProps = $props();
</script>

<AccordionRoot {...props} group={false} bind:value bind:ref />
