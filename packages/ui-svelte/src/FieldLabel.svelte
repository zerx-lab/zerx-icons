<script lang="ts">
  import { fieldLabelAttrs } from "@zerx-ui/core/field";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/field.css";
  import type { FieldLabelProps } from "./field";

  let { htmlFor, for: nativeFor, children, class: className, ref = $bindable(), ...rest }: FieldLabelProps = $props();

  const attrs = fieldLabelAttrs();
</script>

<label bind:this={ref} {...rest} {...attrs} for={htmlFor ?? nativeFor} class={[attrs.class, className]}>
  {@render children?.()}
</label>
