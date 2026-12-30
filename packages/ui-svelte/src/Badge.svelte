<script lang="ts">
  import { badgeAttrs, badgeDotAttrs, badgeHasDot, badgeLabelAttrs } from "@zerx-ui/core/badge";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/badge.css";
  import type { BadgeProps } from "./badge";

  let { variant, size, color, children, class: className, ref = $bindable(), ...rest }: BadgeProps = $props();

  const attrs = $derived(badgeAttrs({ variant, size, color }));
</script>

<span bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>
  {#if badgeHasDot(variant)}<span {...badgeDotAttrs()}></span>{/if}<span {...badgeLabelAttrs()}>{@render children?.()}</span>
</span>
