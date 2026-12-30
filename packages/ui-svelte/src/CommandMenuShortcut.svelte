<script lang="ts">
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/command-menu.css";
  import type { CommandMenuShortcutProps } from "./command-menu";
  import KbdGroup from "./KbdGroup.svelte";

  let { keys }: CommandMenuShortcutProps = $props();
</script>

<KbdGroup data-part="shortcut" {keys} />
