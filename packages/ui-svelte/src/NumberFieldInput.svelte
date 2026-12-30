<script lang="ts">
  import { formatNumber, numberFieldInputAttrs, numberFieldInputMode } from "@zerx-ui/core/number-field";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/number-field.css";
  import { mergeProps } from "./adapter.svelte";
  import { numberFieldContext } from "./context";
  import type { NumberFieldInputProps } from "./number-field";

  let { onKeyDown, onkeydown, ref = $bindable(), ...rest }: NumberFieldInputProps = $props();

  const field = numberFieldContext.require("NumberFieldInput");
  // 不绑在元素上:要赶在行为的内置按键处理之前执行。
  field.onInputKeyDown = (event) => {
    onKeyDown?.(event);
    onkeydown?.(event);
  };

  // `mergeProps` 丢掉值为 `undefined` 的键,外层 Field 写上的 `aria-describedby` 才不会被抹掉。
  const attrs = $derived(
    mergeProps(rest, { ...numberFieldInputAttrs(field.options) }, {
      id: field.inputId,
      inputmode: numberFieldInputMode(field.options),
      placeholder: field.input.placeholder,
      required: field.input.required,
      autofocus: field.input.autoFocus,
      "aria-label": field.input.ariaLabel,
      "aria-labelledby": field.input.ariaLabelledby,
      "aria-describedby": field.input.ariaDescribedby,
    }),
  );
</script>

<!-- 之后的文字归行为写,不绑 `value`。 -->
<input
  bind:this={ref}
  {...attrs}
  type="text"
  autocomplete="off"
  autocorrect="off"
  spellcheck="false"
  disabled={field.options.disabled}
  readonly={field.options.readOnly}
  defaultValue={formatNumber(field.options.value, field.options.locale, field.options.format)}
/>
