<script lang="ts">
  import { ColorPicker } from "@zerx-ui/svelte";

  let value = $state("#6B97FF");
</script>

<div style="display: flex; flex-direction: column; align-items: center; gap: 12px">
  <ColorPicker bind:value />
  <p style="margin: 0">
    Current: <code>{value}</code>
  </p>
</div>
