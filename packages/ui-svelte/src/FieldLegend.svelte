<script lang="ts">
  import { fieldLegendAttrs } from "@zerx-ui/core/field";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/field.css";
  import type { FieldLegendProps } from "./field";

  let { variant, children, class: className, ref = $bindable(), ...rest }: FieldLegendProps = $props();

  const attrs = $derived(fieldLegendAttrs({ variant }));
</script>

<legend bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>{@render children?.()}</legend>
