<script lang="ts">
  import { file as fileGlyph, minus, plus } from "@zerx-ui/core/glyphs";
  import {
    inputAttrs,
    inputFileBehavior,
    inputIconAttrs,
    inputNumberBehavior,
    inputStepAttrs,
    inputStepsAttrs,
    inputWrapperAttrs,
  } from "@zerx-ui/core/input";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/input.css";
  import { untrack } from "svelte";
  import { behavior, mergeProps } from "./adapter.svelte";
  import Icon from "./Icon.svelte";
  import type { InputProps } from "./input";
  import { textValue } from "./text-value.svelte";

  let {
    type = "text",
    size,
    invalid = false,
    value = $bindable(),
    defaultValue,
    onValueChange,
    onFilesChange,
    ariaLabel,
    disabled,
    readOnly,
    autoFocus,
    autoComplete,
    maxLength,
    class: className,
    ref = $bindable(),
    ...rest
  }: InputProps = $props();

  // 挂载时就给了 `value` 的,表单重置后回到当前值;否则回到 `defaultValue`。
  const controlled = untrack(() => value !== undefined);
  const file = $derived(type === "file");
  const options = $derived({ type: type ?? undefined, size, invalid });
  const wrapper = $derived(inputWrapperAttrs(options));
  const core = $derived(inputAttrs(options));
  const attrs = $derived(
    mergeProps(rest, { ...core, class: undefined }, {
      "aria-label": ariaLabel,
      readonly: readOnly,
      autofocus: autoFocus,
      autocomplete: autoComplete,
      maxlength: maxLength,
    }),
  );
  const locked = $derived(!!(disabled || attrs.readonly));

  const text = textValue(
    () => value,
    (next) => {
      value = next;
      onValueChange?.(next);
    },
  );
  const files = behavior(inputFileBehavior, () => ({ onFilesChange }));
  const steps = behavior(inputNumberBehavior, () => ({}));
</script>

{#snippet control()}
  <input
    bind:this={ref}
    {...attrs}
    {type}
    {disabled}
    class={[core.class, className]}
    defaultValue={file ? undefined : controlled ? value : defaultValue}
    {@attach file ? undefined : text}
  />
{/snippet}

{#if !wrapper}
  {@render control()}
{:else if file}
  <div {...wrapper} {@attach files}>
    <Icon glyph={fileGlyph} {...inputIconAttrs()} />
    {@render control()}
  </div>
{:else}
  <div {...wrapper} {@attach steps}>
    {@render control()}
    <span {...inputStepsAttrs()}>
      <button {...inputStepAttrs(-1)} disabled={locked}><Icon glyph={minus} /></button>
      <button {...inputStepAttrs(1)} disabled={locked}><Icon glyph={plus} /></button>
    </span>
  </div>
{/if}
