<script lang="ts">
  import type { BannerActionProps } from "./banner";
  import Button from "./Button.svelte";

  let { variant = "secondary", ref = $bindable(), ...rest }: BannerActionProps = $props();
</script>

<Button bind:ref {...rest} {variant} size="compact" />
