<!-- streaming-text 示例的逐字文本。 -->
<script lang="ts">
  import type { ThinkingStepStatus } from "@zerx-ui/svelte";

  /** 每个字符的间隔(ms)。 */
  const TYPE_MS = 20;

  let { text, status, playing }: { text: string; status: ThinkingStepStatus; playing: boolean } = $props();

  let length = $state(0);
  const typing = $derived(status === "active" && playing && length < text.length);

  $effect(() => {
    if (!typing) return;
    const timer = setInterval(() => length++, TYPE_MS);
    return () => clearInterval(timer);
  });
</script>

{status === "complete" ? text : text.slice(0, length)}
