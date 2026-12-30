<script lang="ts">
  import {
    fieldSeparatorAttrs,
    fieldSeparatorContentAttrs,
    fieldSeparatorLineAttrs,
  } from "@zerx-ui/core/field";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/field.css";
  import type { FieldSeparatorProps } from "./field";

  let { children, class: className, ref = $bindable(), ...rest }: FieldSeparatorProps = $props();

  const attrs = $derived(fieldSeparatorAttrs({ content: !!children }));
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>
  <span {...fieldSeparatorLineAttrs()}></span>
  {#if children}<span {...fieldSeparatorContentAttrs()}>{@render children()}</span>{/if}
</div>
