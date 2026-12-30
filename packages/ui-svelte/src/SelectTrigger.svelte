<script lang="ts">
  import { chevronDown } from "@zerx-ui/core/glyphs";
  import { menuFormBehavior, menuNativeAttrs } from "@zerx-ui/core/menu";
  import {
    selectErrorAttrs,
    selectFieldAttrs,
    selectPlaceholder,
    selectTriggerAttrs,
    selectTriggerBehavior,
  } from "@zerx-ui/core/select";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/select.css";
  import { behavior, mergeProps } from "./adapter.svelte";
  import { menuOwnerContext, selectContext } from "./context";
  import Icon from "./Icon.svelte";
  import type { SelectTriggerProps } from "./select";

  let {
    variant,
    icon,
    placeholder = selectPlaceholder,
    error,
    disabled,
    class: className,
    style,
    ref = $bindable(),
    id,
    ...rest
  }: SelectTriggerProps = $props();

  const owner = menuOwnerContext.require("SelectTrigger");
  const select = selectContext.require("SelectTrigger");
  const off = $derived(owner.disabled || disabled === true);
  const picked = $derived(select.find(select.value));
  const shownIcon = $derived(picked?.icon ?? icon);
  const trigger = behavior(selectTriggerBehavior, () => ({
    menu: owner.menu,
    open: owner.open,
    disabled: off,
    value: select.value,
    get items() {
      return select.items();
    },
    onOpenChange: owner.setOpen,
    onValueChange: select.setValue,
  }));
  const form = behavior(menuFormBehavior, () => {
    // 值变了要再同步一次 `defaultSelected`。
    void select.value;
    return {
      focusTarget: () => owner.menu.anchor as HTMLElement | null,
      onReset: () => select.setValue(select.initial),
    };
  });
  const attrs = $derived(
    selectTriggerAttrs({
      id: owner.id,
      open: owner.open,
      disabled: off,
      required: select.required,
      variant,
      invalid: !!error,
      empty: !picked,
      triggerId: id ?? undefined,
    }),
  );
  const field = $derived(selectFieldAttrs({ size: owner.size }));
</script>

<div {...field} class={[field.class, className]} {style}>
  <button bind:this={ref} {...mergeProps(rest, { ...attrs })} {@attach trigger}>
    {#if shownIcon}<span data-part="icon" aria-hidden="true">{@render shownIcon()}</span>{/if}
    <span data-part="value">{picked?.label ?? placeholder}</span>
    <span data-part="chevron" aria-hidden="true"><Icon glyph={chevronDown} strokeWidth={2} /></span>
  </button>
  {#if select.name !== undefined || select.required}
    <select
      {...menuNativeAttrs()}
      name={select.name}
      required={select.required}
      disabled={off}
      value={select.value}
      onchange={(event) => select.setValue(event.currentTarget.value)}
      {@attach form}
    >
      <option value=""></option>
      {#if select.value}<option value={select.value} selected></option>{/if}
    </select>
  {/if}
  {#if error}<span {...selectErrorAttrs(owner.id)}>{error}</span>{/if}
</div>
