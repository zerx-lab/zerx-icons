<script lang="ts">
  import { checkboxBoxAttrs, checkboxItemAttrs } from "@zerx-ui/core/checkbox-group";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/checkbox-group.css";
  import { mergeProps } from "./adapter.svelte";
  import type { CheckboxItemProps } from "./checkbox-group";
  import CheckboxMark from "./CheckboxMark.svelte";
  import { checkboxGroupContext } from "./context";

  let { value, label, class: className, ref = $bindable(), ...rest }: CheckboxItemProps = $props();

  const group = checkboxGroupContext.get();
  const checked = $derived(group?.value.includes(value) ?? false);
  const attrs = $derived(checkboxItemAttrs({ value, label, checked }));
</script>

<div bind:this={ref} {...mergeProps(rest, { ...attrs })} class={[attrs.class, className]}>
  <span {...checkboxBoxAttrs(checked)}><CheckboxMark /></span>
  <span data-part="text"><span aria-hidden="true">{label}</span><span>{label}</span></span>
</div>
