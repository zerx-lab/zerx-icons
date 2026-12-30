<script lang="ts">
  import {
    numberFieldGroupAttrs,
    numberFieldGroupBehavior,
    numberFieldHighlightAttrs,
    numberFieldSteppersAttrs,
  } from "@zerx-ui/core/number-field";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/number-field.css";
  import { behavior } from "./adapter.svelte";
  import { numberFieldContext } from "./context";
  import type { NumberFieldGroupProps } from "./number-field";
  import NumberFieldDecrement from "./NumberFieldDecrement.svelte";
  import NumberFieldIncrement from "./NumberFieldIncrement.svelte";
  import NumberFieldInput from "./NumberFieldInput.svelte";

  let { children, ref = $bindable(), ...rest }: NumberFieldGroupProps = $props();

  const field = numberFieldContext.require("NumberFieldGroup");
  const group = behavior(numberFieldGroupBehavior, () => ({}));
</script>

<div bind:this={ref} {...rest} {...numberFieldGroupAttrs()} {@attach group}>
  <div {...numberFieldHighlightAttrs()}></div>
  {#if children}
    {@render children()}
  {:else}
    <NumberFieldInput />
    {#if field.options.steppers}
      <span {...numberFieldSteppersAttrs()}>
        <NumberFieldDecrement />
        <NumberFieldIncrement />
      </span>
    {/if}
  {/if}
</div>
