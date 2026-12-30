<!-- `ComboboxInput` 与 `ComboboxChips` 共用的字段。 -->
<script lang="ts">
  import {
    comboboxChipAttrs,
    comboboxChipRemoveAttrs,
    comboboxChipsBehavior,
    comboboxClearAttrs,
    comboboxControlAttrs,
    comboboxErrorAttrs,
    comboboxFieldAttrs,
    comboboxFieldBehavior,
    comboboxInputAttrs,
    comboboxPlaceholder,
    comboboxText,
    comboboxToggleAttrs,
  } from "@zerx-ui/core/combobox";
  import { chevronDown, close } from "@zerx-ui/core/glyphs";
  import { menuFormBehavior, menuNativeAttrs } from "@zerx-ui/core/menu";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/combobox.css";
  import { behavior, mergeProps } from "./adapter.svelte";
  import type { ComboboxInputProps } from "./combobox";
  import { comboboxContext } from "./context";
  import Icon from "./Icon.svelte";
  import Input from "./Input.svelte";

  let {
    chips,
    variant,
    icon,
    placeholder = comboboxPlaceholder,
    error,
    clearable = false,
    size,
    disabled,
    class: className,
    style,
    id: inputId,
    ref = $bindable(),
    ...rest
  }: ComboboxInputProps & { chips: boolean } = $props();

  const combobox = comboboxContext.require("ComboboxInput 或 ComboboxChips");
  const off = $derived(combobox.disabled || disabled === true);
  const text = $derived(comboboxText(combobox.items, combobox.selected, combobox.multiple, combobox.draft));

  function labelOf(value: string): string {
    return combobox.items.find((item) => item.value === value)?.label ?? value;
  }
  function reset(): void {
    combobox.setDraft(null);
    combobox.setQuery("");
  }
  function clearSelection(): void {
    if (combobox.selected.length) combobox.setSelected([]);
  }

  const field = behavior(comboboxFieldBehavior, () => ({
    controller: combobox.controller,
    open: combobox.open,
    disabled: off,
    multiple: combobox.multiple,
    selected: combobox.selected.length > 0,
    onOpenChange: combobox.setOpen,
    onInput: (next: string, composing: boolean) => {
      combobox.setDraft(next);
      if (!composing) combobox.setQuery(next);
    },
    onClose: reset,
    onClear: () => {
      clearSelection();
      reset();
    },
    onClearSelection: clearSelection,
    onRemove: (value: string) => combobox.setSelected(combobox.selected.filter((other) => other !== value)),
  }));
  const chipRow = behavior(comboboxChipsBehavior, () => undefined);
  const form = behavior(menuFormBehavior, () => {
    // 选中值变了要再同步一次 `defaultSelected`。
    void combobox.selected;
    return {
      focusTarget: () => combobox.controller.input,
      onReset: () => {
        combobox.setSelected(combobox.initial);
        reset();
      },
    };
  });

  const attrs = $derived(
    comboboxFieldAttrs({
      variant,
      size: size ?? combobox.size,
      open: combobox.open,
      disabled: off,
      invalid: !!error,
      multiple: chips,
      icon: !!icon,
      chips: chips && combobox.selected.length > 0,
    }),
  );
  const inputAttrs = $derived(
    comboboxInputAttrs({ id: combobox.id, open: combobox.open, invalid: !!error, inputId: inputId ?? undefined }),
  );
</script>

{#snippet input()}
  <!-- 多选时输入框按已输入的字数占宽,放不下才换行。 -->
  <Input
    bind:ref
    {...mergeProps(rest, { ...inputAttrs })}
    style={chips ? `inline-size: ${text.length + 1}ch` : undefined}
    value={text}
    disabled={off}
    placeholder={chips && combobox.selected.length > 0 ? undefined : placeholder}
    autoComplete="off"
  />
{/snippet}

<div {...attrs} class={[attrs.class, className]} {style}>
  <div {...comboboxControlAttrs()} {@attach field}>
    {#if icon}<span data-part="icon" aria-hidden="true">{@render icon()}</span>{/if}
    {#if chips}
      <div data-part="chips" {@attach chipRow}>
        {#each combobox.selected as value (value)}
          <span {...comboboxChipAttrs(value, labelOf(value), combobox.items.find((item) => item.value === value)?.color)}>
            <span data-part="chip-label">{labelOf(value)}</span>
            <button {...comboboxChipRemoveAttrs(labelOf(value))} disabled={off}><Icon glyph={close} /></button>
          </span>
        {/each}
        {@render input()}
      </div>
    {:else}
      {@render input()}
    {/if}
    {#if clearable}
      <button {...comboboxClearAttrs(combobox.selected.length > 0 || text !== "")} disabled={off}>
        <Icon glyph={close} />
      </button>
    {/if}
    <button {...comboboxToggleAttrs()} disabled={off}><Icon glyph={chevronDown} strokeWidth={2} /></button>
  </div>
  {#if combobox.name !== undefined || combobox.required}
    <!-- 参与原生表单与校验的隐藏控件。 -->
    <select
      {...menuNativeAttrs()}
      name={combobox.name}
      required={combobox.required}
      multiple={combobox.multiple}
      disabled={off}
      value={combobox.multiple ? combobox.selected : (combobox.selected[0] ?? "")}
      onchange={(event) =>
        combobox.setSelected(Array.from(event.currentTarget.selectedOptions, (option) => option.value).filter(Boolean))}
      {@attach form}
    >
      {#if !combobox.multiple}<option value=""></option>{/if}
      {#each combobox.selected as value (value)}<option {value} selected></option>{/each}
    </select>
  {/if}
  {#if error}<span {...comboboxErrorAttrs(combobox.id)}>{error}</span>{/if}
</div>
