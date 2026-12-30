<!--
  弹层没打开过也要有全部选项(trigger 显示标签、打字换值),而 Svelte 读不到子节点的属性:
  把弹层内容另挂一份到游离节点上,里面的 `SelectItem` 只登记数据。
-->
<script lang="ts">
  import { getAllContexts, mount, unmount, type Snippet } from "svelte";
  import { selectCollectContext } from "./context";
  import PortalContent from "./PortalContent.svelte";

  let { children }: { children?: Snippet | undefined } = $props();

  selectCollectContext.set(true);
  const context = getAllContexts();

  $effect(() => {
    if (!children) return;
    const instance = mount(PortalContent, { target: document.createElement("div"), props: { children }, context });
    return () => void unmount(instance);
  });
</script>
