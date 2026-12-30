<!-- 每个示例底部的“重放”:重建内容,受控状态一并清空。 -->
<script lang="ts">
  import { Button } from "@zerx-ui/svelte";
  import type { Snippet } from "svelte";

  let { height, children }: { height: number; children: Snippet } = $props();

  let run = $state(0);
</script>

<div style="display: flex; flex-direction: column; gap: 12px; width: 100%; max-width: 520px; min-height: {height}px">
  {#key run}{@render children()}{/key}
  <div style="margin-top: auto">
    <Button variant="ghost" size="compact" onClick={() => run++}>Replay</Button>
  </div>
</div>
