<script lang="ts">
  import { askActionItem } from "@zerx-ui/core/ask-user-questions";
  import * as layout from "@zerx-ui/core/primitives/layout";
  import type { Snippet } from "svelte";
  import { behavior } from "./adapter.svelte";

  let {
    name,
    exiting,
    onExited,
    children,
  }: { name: string; exiting: boolean; onExited: (name: string) => void; children: Snippet } = $props();

  const entering = behavior(layout.itemBehavior, () => ({
    ...askActionItem,
    exiting,
    onExitComplete: () => onExited(name),
  }));
</script>

<span data-part="action" data-exiting={exiting ? "" : undefined} {@attach entering}>{@render children()}</span>
