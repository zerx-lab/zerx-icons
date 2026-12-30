<script lang="ts">
  import { checkboxAttrs, checkboxBehavior, checkboxInputAttrs } from "@zerx-ui/core/checkbox";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/checkbox.css";
  import { behavior, controllable, mergeProps } from "./adapter.svelte";
  import type { CheckboxProps } from "./checkbox";
  import CheckboxMark from "./CheckboxMark.svelte";

  let {
    checked = $bindable(),
    defaultChecked = false,
    indeterminate,
    onCheckedChange,
    disabled,
    invalid,
    size,
    id,
    name,
    value = "on",
    required,
    ariaLabel,
    class: className,
    ref = $bindable(),
    ...rest
  }: CheckboxProps = $props();

  const selected = controllable(
    () => checked,
    (next) => {
      checked = next;
    },
    () => defaultChecked,
    (next) => onCheckedChange?.(next),
  );

  const hasInput = $derived(name !== undefined || !!required);
  const toggle = behavior(checkboxBehavior, () => {
    // 隐藏 input 后出现时也要 update 一次,行为才找得到它。
    void hasInput;
    return {
      checked: selected.current,
      indeterminate,
      disabled,
      onCheckedChange: (next: boolean) => {
        // 半选时点击要报告 true,即使内部值本来就是 true。
        if (next === selected.current) onCheckedChange?.(next);
        else selected.current = next;
      },
    };
  });
  const attrs = $derived(
    checkboxAttrs({ checked: selected.current, indeterminate, disabled, invalid, size, id, ariaLabel }),
  );
</script>

<button bind:this={ref} {...mergeProps(rest, { ...attrs })} type="button" class={[attrs.class, className]} {@attach toggle}>
  <CheckboxMark />
</button>
{#if hasInput}
  <input type="checkbox" {...checkboxInputAttrs()} {name} {value} {required} {disabled} />
{/if}
