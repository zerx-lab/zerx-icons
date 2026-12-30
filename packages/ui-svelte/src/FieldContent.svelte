<script lang="ts">
  import { fieldContentAttrs } from "@zerx-ui/core/field";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/field.css";
  import type { FieldContentProps } from "./field";

  let { children, class: className, ref = $bindable(), ...rest }: FieldContentProps = $props();

  const attrs = fieldContentAttrs();
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>{@render children?.()}</div>
