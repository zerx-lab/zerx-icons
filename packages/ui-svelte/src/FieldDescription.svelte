<script lang="ts">
  import { fieldDescriptionAttrs } from "@zerx-ui/core/field";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/field.css";
  import type { FieldDescriptionProps } from "./field";

  let { id, children, class: className, ref = $bindable(), ...rest }: FieldDescriptionProps = $props();

  const uid = $props.id();
  const attrs = $derived(fieldDescriptionAttrs({ id: id ?? `zx-${uid}-description` }));
</script>

<p bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>{@render children?.()}</p>
