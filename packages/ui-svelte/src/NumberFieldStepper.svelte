<script lang="ts">
  import { minus, plus } from "@zerx-ui/core/glyphs";
  import { numberFieldStepperAttrs, numberFieldStepperDisabled } from "@zerx-ui/core/number-field";
  import { untrack } from "svelte";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/number-field.css";
  import { numberFieldContext } from "./context";
  import Icon from "./Icon.svelte";
  import type { NumberFieldDecrementProps } from "./number-field";

  let {
    direction,
    part,
    children,
    ref = $bindable(),
    ...rest
  }: NumberFieldDecrementProps & { direction: 1 | -1; part: string } = $props();

  // `part` 只用于报错信息,挂载后不会变。
  const field = numberFieldContext.require(untrack(() => part));
  const attrs = $derived(
    numberFieldStepperAttrs(direction, {
      controls: field.inputId,
      disabled: numberFieldStepperDisabled(field.options, direction),
    }),
  );
</script>

<button bind:this={ref} {...rest} {...attrs}>
  {#if children}{@render children()}{:else}<Icon glyph={direction > 0 ? plus : minus} />{/if}
</button>
