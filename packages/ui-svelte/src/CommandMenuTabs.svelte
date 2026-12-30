<script lang="ts">
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/command-menu.css";
  import { untrack } from "svelte";
  import type { CommandMenuTabsProps } from "./command-menu";
  import { commandMenuContext } from "./context";
  import Tabs from "./Tabs.svelte";
  import TabsItem from "./TabsItem.svelte";
  import TabsList from "./TabsList.svelte";

  let { tabs, value = $bindable(), defaultValue, onValueChange, children }: CommandMenuTabsProps = $props();

  const menu = commandMenuContext.require("CommandMenuTabs");
  // 页脚的 `Tabs ← →` 提示看它在不在。
  $effect(() => {
    untrack(() => menu.setTabs(true));
    return () => menu.setTabs(false);
  });
</script>

<div data-part="tabs" data-zx-size="compact">
  <Tabs bind:value defaultValue={defaultValue ?? tabs[0]?.value} {onValueChange} size="compact">
    <TabsList ariaLabel="Command categories">
      {#each tabs as tab (tab.value)}
        <TabsItem value={tab.value} label={tab.label} icon={tab.icon} />
      {/each}
    </TabsList>
  </Tabs>
  {@render children?.()}
</div>
