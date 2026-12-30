<script lang="ts">
  import { fieldAttrs, fieldBehavior } from "@zerx-ui/core/field";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/field.css";
  import { behavior, mergeProps } from "./adapter.svelte";
  import type { FieldProps } from "./field";

  let {
    orientation,
    invalid,
    ariaLabel,
    ariaLabelledby,
    children,
    class: className,
    ref = $bindable(),
    ...rest
  }: FieldProps = $props();

  const core = $derived(fieldAttrs({ orientation, invalid, ariaLabel, ariaLabelledby }));
  const field = behavior(fieldBehavior, () => ({}));
</script>

<div bind:this={ref} {...mergeProps(rest, { ...core, class: undefined })} class={[core.class, className]} {@attach field}>
  {@render children?.()}
</div>
