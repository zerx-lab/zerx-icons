<script lang="ts">
  import type { Glyph } from "@zerx-ui/core/glyphs";
  import { SidebarGroupAction } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";

  let { label, glyph }: { label: string; glyph: Glyph } = $props();
</script>

<SidebarGroupAction {label}>
  <Icon {glyph} />
</SidebarGroupAction>
