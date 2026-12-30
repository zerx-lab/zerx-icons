<script lang="ts">
  import * as layout from "@zerx-ui/core/primitives/layout";
  import type { Snippet } from "svelte";
  import { behavior } from "./adapter.svelte";
  import AskUserAction from "./AskUserAction.svelte";
  import { createExiting } from "./list.svelte";

  let {
    part,
    names,
    render,
    children,
  }: {
    part: string;
    names: readonly string[];
    render: Snippet<[string]>;
    children?: Snippet;
  } = $props();

  const actions = createExiting(
    () => names,
    (name) => name,
  );
  const reflowing = behavior(layout.behavior, () => ({}));
</script>

<div data-part={part} data-zx-layout="" {@attach reflowing}>
  {#each actions.entries as entry (entry.key)}
    <AskUserAction name={entry.key} exiting={entry.exiting} onExited={actions.remove}>
      {@render render(entry.key)}
    </AskUserAction>
  {/each}
  {@render children?.()}
</div>
