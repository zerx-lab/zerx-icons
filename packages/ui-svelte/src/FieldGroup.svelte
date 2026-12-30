<script lang="ts">
  import { fieldGroupAttrs } from "@zerx-ui/core/field";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/field.css";
  import type { FieldGroupProps } from "./field";

  let { children, class: className, ref = $bindable(), ...rest }: FieldGroupProps = $props();

  const attrs = fieldGroupAttrs();
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>{@render children?.()}</div>
