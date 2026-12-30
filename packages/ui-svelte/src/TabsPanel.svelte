<script lang="ts">
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/tabs.css";
  import { tabPanelAttrs } from "@zerx-ui/core/tabs";
  import { mergeProps } from "./adapter.svelte";
  import { tabsContext } from "./context";
  import type { TabsPanelProps } from "./tabs";

  let { value, children, class: className, ref = $bindable(), ...rest }: TabsPanelProps = $props();

  const tabs = tabsContext.require("TabsPanel");
  const selected = $derived(tabs.value === value);
  const attrs = $derived(tabPanelAttrs({ value, baseId: tabs.baseId }));
</script>

<div bind:this={ref} {...mergeProps(rest, { ...attrs })} class={[attrs.class, className]} hidden={!selected}>
  {#if selected}{@render children?.()}{/if}
</div>
