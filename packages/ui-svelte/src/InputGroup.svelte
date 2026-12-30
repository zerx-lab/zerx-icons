<script lang="ts">
  import { inputGroupAttrs, inputGroupBehavior } from "@zerx-ui/core/input-group";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/input-group.css";
  import { behavior } from "./adapter.svelte";
  import { inputGroupContext } from "./context";
  import type { InputGroupProps } from "./input-group";

  let { size, children, class: className, ref = $bindable(), ...rest }: InputGroupProps = $props();

  inputGroupContext.set(true);
  const attrs = $derived(inputGroupAttrs({ size }));
  const group = behavior(inputGroupBehavior, () => ({}));
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach group}>
  {@render children?.()}
</div>
