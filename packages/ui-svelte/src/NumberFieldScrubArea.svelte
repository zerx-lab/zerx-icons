<script lang="ts">
  import {
    numberFieldScrubAttrs,
    numberFieldScrubSizerAttrs,
    numberFieldScrubTextAttrs,
  } from "@zerx-ui/core/number-field";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/number-field.css";
  import { numberFieldContext } from "./context";
  import type { NumberFieldScrubAreaProps } from "./number-field";

  let { pixelsPerStep, children, ref = $bindable(), ...rest }: NumberFieldScrubAreaProps = $props();

  const field = numberFieldContext.require("NumberFieldScrubArea");
  const attrs = $derived(
    numberFieldScrubAttrs({ pixelsPerStep, disabled: field.options.disabled, readOnly: field.options.readOnly }),
  );
</script>

<label bind:this={ref} {...rest} {...attrs} for={field.inputId}>
  <span {...numberFieldScrubSizerAttrs()}>{@render children?.()}</span>
  <span {...numberFieldScrubTextAttrs()}>{@render children?.()}</span>
</label>
