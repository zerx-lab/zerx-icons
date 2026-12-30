<script lang="ts">
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/tabs.css";
  import { tabsListAttrs, tabsListBehavior } from "@zerx-ui/core/tabs";
  import { behavior, mergeProps } from "./adapter.svelte";
  import { tabsContext, tabsListContext } from "./context";
  import type { TabsListProps } from "./tabs";

  let { ariaLabel, children, class: className, ref = $bindable(), ...rest }: TabsListProps = $props();

  const tabs = tabsContext.require("TabsList");
  let mountedItems = $state(0);
  tabsListContext.set(() => {
    mountedItems += 1;
  });

  const list = behavior(tabsListBehavior, () => {
    // tab 后加进来时也要 update 一次:收起文字、补选第一项。
    void mountedItems;
    return {
      value: tabs.value,
      activeLabel: tabs.activeLabel,
      onValueChange: tabs.setValue,
      onFallbackValue: tabs.setFallback,
    };
  });
  const attrs = $derived(tabsListAttrs({ ariaLabel, size: tabs.size, activeLabel: tabs.activeLabel }));
</script>

<div bind:this={ref} {...mergeProps(rest, { ...attrs })} class={[attrs.class, className]} {@attach list}>
  <div data-part="indicator" aria-hidden="true"></div>
  <div data-part="highlight" aria-hidden="true"></div>
  <div data-part="highlight-ghost" aria-hidden="true"></div>
  {@render children?.()}
  <div data-part="focus-ring" aria-hidden="true"></div>
</div>
