<script lang="ts">
  import { ThinkingIndicator } from "@zerx-ui/svelte";

  let { showIcon = true }: { showIcon?: boolean } = $props();
</script>

<ThinkingIndicator {showIcon} />
