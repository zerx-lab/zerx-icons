<script lang="ts">
  import { circleAlert } from "@zerx-ui/core/glyphs";
  import {
    inputFieldAttrs,
    inputFieldControlAttrs,
    inputFieldErrorAttrs,
    inputFieldIconAttrs,
    inputFieldInputAttrs,
    inputFieldLabelAttrs,
    inputFieldLabelSizerAttrs,
    inputFieldLabelTextAttrs,
  } from "@zerx-ui/core/input-group";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/input-group.css";
  import { untrack } from "svelte";
  import { mergeProps } from "./adapter.svelte";
  import { inputGroupContext } from "./context";
  import Icon from "./Icon.svelte";
  import type { InputFieldProps } from "./input-group";
  import { textValue } from "./text-value.svelte";

  let {
    label,
    labelHidden = false,
    value = $bindable(),
    defaultValue,
    onValueChange,
    icon,
    error,
    disabled = false,
    type = "text",
    id,
    readOnly,
    autoComplete,
    class: className,
    ref = $bindable(),
    ...rest
  }: InputFieldProps = $props();

  inputGroupContext.require("InputField");
  const uid = $props.id();
  const inputId = $derived(id ?? `zx-${uid}`);
  const errorId = `zx-${uid}-error`;
  const invalid = $derived(!!error);
  const controlled = untrack(() => value !== undefined);
  const attrs = $derived(
    mergeProps(rest, { ...inputFieldInputAttrs({ invalid, errorId }) }, {
      readonly: readOnly,
      autocomplete: autoComplete,
    }),
  );
  const text = textValue(
    () => value,
    (next) => {
      value = next;
      onValueChange?.(next);
    },
  );
</script>

<div {...inputFieldAttrs({ disabled: disabled ?? undefined, invalid })} class={className}>
  <label {...inputFieldLabelAttrs({ labelHidden })} for={inputId}>
    <span {...inputFieldLabelSizerAttrs()}>{label}</span>
    <span {...inputFieldLabelTextAttrs()}>{label}</span>
  </label>
  <div {...inputFieldControlAttrs()}>
    {#if icon}<span {...inputFieldIconAttrs()}>{@render icon()}</span>{/if}
    <input
      bind:this={ref}
      {...attrs}
      id={inputId}
      {type}
      {disabled}
      defaultValue={controlled ? value : defaultValue}
      {@attach text}
    />
  </div>
  {#if error}
    <div {...inputFieldErrorAttrs({ id: errorId })}>
      <Icon glyph={circleAlert} strokeWidth={2} />
      <span>{error}</span>
    </div>
  {/if}
</div>
