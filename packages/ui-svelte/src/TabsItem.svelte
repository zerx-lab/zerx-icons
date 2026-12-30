<script lang="ts">
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/tabs.css";
  import { tabAttrs } from "@zerx-ui/core/tabs";
  import { untrack } from "svelte";
  import { mergeProps } from "./adapter.svelte";
  import { tabsContext, tabsListContext } from "./context";
  import type { TabsItemProps } from "./tabs";

  let { value, label, icon, class: className, ref = $bindable(), ...rest }: TabsItemProps = $props();

  const tabs = tabsContext.require("TabsItem");
  const itemMounted = tabsListContext.get();
  const selected = $derived(tabs.value === value);
  const attrs = $derived(
    tabAttrs({ value, label, selected, baseId: tabs.baseId, collapsed: tabs.activeLabel && !!icon && !selected }),
  );

  $effect(() => untrack(() => itemMounted?.()));
</script>

<button bind:this={ref} {...mergeProps(rest, { ...attrs })} type="button" class={[attrs.class, className]}>
  {#if icon}
    <span data-part="icon" aria-hidden="true">{@render icon()}</span>
  {/if}
  <span data-part="label">
    <span data-part="text"><span aria-hidden="true">{label}</span><span>{label}</span></span>
  </span>
</button>
