<script lang="ts">
  import { fieldSetAttrs } from "@zerx-ui/core/field";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/field.css";
  import type { FieldSetProps } from "./field";

  let { children, class: className, ref = $bindable(), ...rest }: FieldSetProps = $props();

  const attrs = fieldSetAttrs();
</script>

<fieldset bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>{@render children?.()}</fieldset>
