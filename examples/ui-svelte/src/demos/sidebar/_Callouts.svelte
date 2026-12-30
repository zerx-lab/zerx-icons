<script lang="ts">
  import { close } from "@zerx-ui/core/glyphs";
  import { sidebarCalloutsBehavior, sidebarPart } from "@zerx-ui/core/sidebar";
  import { behavior } from "@zerx-ui/svelte/adapter";
  import IconAction from "./_IconAction.svelte";
  import type { Callout } from "./_shared.ts";

  /** 提示卡堆叠;全部关掉后过一会儿补回来。 */
  let { banner = false }: { banner?: boolean } = $props();

  const callouts: Callout[] = [
    { id: "trial", title: "Trial ends Friday", body: "Add a card to keep your history." },
    { id: "invite", title: "Invite your team", body: "Three seats are still free." },
    { id: "update", title: "Version 4 is out", body: "Faster search and saved views." },
  ];

  let items = $state.raw(callouts);
  $effect(() => {
    if (items.length > 0) return;
    const timer = setTimeout(() => (items = callouts), 1600);
    return () => clearTimeout(timer);
  });
  const stack = behavior(sidebarCalloutsBehavior, () => ({
    expandable: !banner,
    onDismiss: (id: string) => {
      items = items.filter((item) => item.id !== id);
    },
  }));
</script>

<div {...sidebarPart("callouts")} {@attach stack}>
  {#each items as item (item.id)}
    <div data-part="callout" data-value={item.id}>
      {#if banner}
        <div
          aria-hidden="true"
          style="height: 72px; background: linear-gradient(135deg, var(--zx-accent), color-mix(in oklab, var(--zx-accent) 20%, transparent))"
        ></div>
      {/if}
      <div style="padding: 8px 36px 8px 12px">
        <div style="font-variation-settings: 'opsz' var(--zx-opsz-semibold); font-weight: var(--zx-fw-semibold)">
          {item.title}
        </div>
        <div style="color: var(--zx-muted-foreground); font-size: var(--zx-fs-caption); line-height: var(--zx-lh-caption)">
          {item.body}
        </div>
      </div>
      <span data-part="callout-close" style="position: absolute; top: 6px; right: 6px">
        <IconAction label={`Dismiss ${item.title}`} glyph={close} />
      </span>
    </div>
  {/each}
</div>
