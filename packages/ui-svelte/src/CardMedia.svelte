<script lang="ts">
  import { cardLogos, cardMediaAttrs } from "@zerx-ui/core/card";
  import type { CardMediaProps } from "./card";

  let { icon, logo, logoAlt = "", size = 22, accent, ref = $bindable(), ...rest }: CardMediaProps = $props();

  const logos = $derived(cardLogos(logo));
</script>

<span bind:this={ref} {...rest} {...cardMediaAttrs({ logo: logos.length > 0, accent })}>
  {#if logos.length === 0}
    {@render icon?.()}
  {:else}
    <img data-part="logo" src={logos[0]} alt={logoAlt} width={size} height={size} />
    {#if logos.length > 1}
      <span data-part="link" aria-hidden="true"></span>
      <img data-part="logo" src={logos[1]} alt="" width={size} height={size} />
    {/if}
  {/if}
</span>
