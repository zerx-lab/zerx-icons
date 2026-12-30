<script lang="ts">
  import {
    autocompleteClearAttrs,
    autocompleteControlAttrs,
    autocompleteFieldAttrs,
    autocompleteFieldBehavior,
    autocompleteGhostAttrs,
    autocompleteInputAttrs,
  } from "@zerx-ui/core/autocomplete";
  import { comboboxPlaceholder } from "@zerx-ui/core/combobox";
  import { arrowDown, close, spinner } from "@zerx-ui/core/glyphs";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/autocomplete.css";
  import { behavior, mergeProps } from "./adapter.svelte";
  import type { AutocompleteInputProps } from "./autocomplete";
  import { autocompleteContext } from "./context";
  import Icon from "./Icon.svelte";
  import Input from "./Input.svelte";
  import Kbd from "./Kbd.svelte";

  let {
    icon,
    placeholder = comboboxPlaceholder,
    error = false,
    clearable = false,
    disabled,
    class: className,
    style,
    id: inputId,
    ref = $bindable(),
    ...rest
  }: AutocompleteInputProps = $props();

  const autocomplete = autocompleteContext.require("AutocompleteInput");
  const off = $derived(autocomplete.disabled || disabled === true);
  const field = behavior(autocompleteFieldBehavior, () => {
    // 文字变了要重新量补全放不放得下。
    void autocomplete.text;
    return {
      controller: autocomplete.controller,
      open: autocomplete.open,
      shown: autocomplete.shown,
      disabled: off,
      loading: autocomplete.loading,
      completion: autocomplete.completion,
      onOpenChange: autocomplete.setOpen,
      onInput: (next: string, composing: boolean) => {
        autocomplete.setDraft(composing ? next : null);
        if (!composing) autocomplete.setValue(next);
      },
      onPick: (label: string) => {
        autocomplete.setDraft(null);
        autocomplete.setValue(label);
        autocomplete.setOpen(false);
      },
      onClear: () => {
        autocomplete.setDraft(null);
        autocomplete.setValue("");
      },
    };
  });
  const attrs = $derived(
    autocompleteFieldAttrs({
      size: autocomplete.size,
      open: autocomplete.shown,
      disabled: off,
      invalid: error,
      loading: autocomplete.loading,
    }),
  );
  const inputAttrs = $derived(
    autocompleteInputAttrs({
      id: autocomplete.id,
      open: autocomplete.shown,
      invalid: error,
      loading: autocomplete.loading,
      inputId: inputId ?? undefined,
    }),
  );
</script>

{#snippet spin()}
  <span data-part="spinner" aria-hidden="true"><Icon glyph={spinner} /></span>
{/snippet}

<div {...attrs} class={[attrs.class, className]} {style}>
  <div {...autocompleteControlAttrs()} {@attach field}>
    {#if icon}
      <span data-part="leading">
        <span data-part="icon" aria-hidden="true">{@render icon()}</span>
        {@render spin()}
      </span>
    {/if}
    <span data-part="area">
      <Input
        bind:ref
        {...mergeProps(rest, { ...inputAttrs })}
        value={autocomplete.text}
        disabled={off}
        {placeholder}
        autoComplete="off"
      />
      {#if autocomplete.completion !== null}
        <!-- 补全要和输入框里的字逐字对齐,中间不能混进空白。 -->
        <span {...autocompleteGhostAttrs()}
          ><span data-part="ghost-typed">{autocomplete.text}</span><span data-part="ghost-rest"
            >{autocomplete.completion.slice(autocomplete.text.length)}</span
          ><Kbd>Tab</Kbd></span
        >
      {/if}
    </span>
    <span data-part="hint" aria-hidden="true"><Icon glyph={arrowDown} /></span>
    {#if !icon}{@render spin()}{/if}
    {#if clearable}
      <button {...autocompleteClearAttrs(autocomplete.text !== "")} disabled={off}><Icon glyph={close} /></button>
    {/if}
  </div>
</div>
