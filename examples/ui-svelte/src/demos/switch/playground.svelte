<script lang="ts">
  import { Switch } from "@zerx-ui/svelte";

  let { label = "Sync in background", disabled }: { label?: string; disabled?: boolean } = $props();
</script>

<Switch {label} disabled={disabled || undefined} />
