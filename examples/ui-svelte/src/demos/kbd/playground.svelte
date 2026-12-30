<script lang="ts">
  import { KbdGroup, type KbdTone } from "@zerx-ui/svelte";

  let { keys = "mod+shift+p", tone = "default" }: { keys?: string; tone?: KbdTone } = $props();
</script>

<!-- inverted 键帽要放在深色表面上才看得见。 -->
<div
  style:display="inline-flex"
  style:padding="12px"
  style:border-radius="8px"
  style:background={tone === "inverted" ? "var(--zx-foreground)" : undefined}
>
  <KbdGroup {keys} {tone} />
</div>
