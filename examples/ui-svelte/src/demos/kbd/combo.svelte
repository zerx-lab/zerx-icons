<script lang="ts">
  import { KbdGroup } from "@zerx-ui/svelte";
</script>

<div style="display: flex; flex-wrap: wrap; gap: 16px">
  <KbdGroup keys="mod+k" />
  <KbdGroup keys="mod+shift+p" />
  <KbdGroup keys="alt+↑" />
  <KbdGroup keys={["Page Up"]} />
</div>
