<script lang="ts">
  import { getAllContexts, mount, unmount, type Snippet } from "svelte";
  import { portalTarget } from "./adapter.svelte";
  import PortalContent from "./PortalContent.svelte";

  let { children }: { children: Snippet } = $props();

  const target = portalTarget();
  const context = getAllContexts();

  // 单独挂一棵到目标节点上,而不是搬动 DOM:搬走的节点 Svelte 卸载时找不对。
  $effect(() => {
    const instance = mount(PortalContent, { target: target() ?? document.body, props: { children }, context });
    return () => void unmount(instance);
  });
</script>
