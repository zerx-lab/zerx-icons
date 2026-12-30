<script lang="ts">
  import { radioInputAttrs, radioItemAttrs } from "@zerx-ui/core/radio-group";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/radio-group.css";
  import { untrack } from "svelte";
  import { mergeProps } from "./adapter.svelte";
  import { radioGroupContext } from "./context";
  import type { RadioItemProps } from "./radio-group";

  let { value, label, class: className, ref = $bindable(), ...rest }: RadioItemProps = $props();

  const group = radioGroupContext.get();
  const checked = $derived(group?.value === value);
  const attrs = $derived(radioItemAttrs({ value, label, checked, tabStop: checked }));

  $effect(() => untrack(() => group?.itemMounted()));
</script>

<div bind:this={ref} {...mergeProps(rest, { ...attrs })} class={[attrs.class, className]}>
  <span data-part="circle" aria-hidden="true"><span data-part="dot"></span></span>
  <span data-part="text"><span aria-hidden="true">{label}</span><span>{label}</span></span>
</div>
{#if group?.name !== undefined}
  <input type="radio" {...radioInputAttrs()} name={group.name} {value} required={group.required} />
{/if}
