<script lang="ts">
  import { fieldTitleAttrs } from "@zerx-ui/core/field";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/field.css";
  import type { FieldTitleProps } from "./field";

  let { children, class: className, ref = $bindable(), ...rest }: FieldTitleProps = $props();

  const attrs = fieldTitleAttrs();
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>{@render children?.()}</div>
