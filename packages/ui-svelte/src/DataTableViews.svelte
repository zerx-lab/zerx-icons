<script lang="ts">
  import { reorderBehavior, viewRenameBehavior, type DataTableView } from "@zerx-ui/core/data-table";
  import { close } from "@zerx-ui/core/glyphs";
  import * as collapse from "@zerx-ui/core/primitives/collapse";
  import * as layout from "@zerx-ui/core/primitives/layout";
  import { untrack } from "svelte";
  import type { Attachment } from "svelte/attachments";
  import { behavior } from "./adapter.svelte";
  import type { DataTableViewsProps } from "./data-table";
  import { keepFocus } from "./data-table-helpers";
  import Icon from "./Icon.svelte";
  import Tabs from "./Tabs.svelte";
  import TabsItem from "./TabsItem.svelte";
  import TabsList from "./TabsList.svelte";
  import Tooltip from "./Tooltip.svelte";

  let { views: api, firstLabel = "All", onDelete, size }: DataTableViewsProps = $props();

  const ALL = "__all";
  /** 拖动或 `Alt + 方向键` 换序后标签滑到新位置。 */
  const TAB_LAYOUT = { items: '[role="tab"]', tier: "moderate" } as const;

  let renaming = $state.raw<{ id: string; draft: string } | null>(null);
  let container: HTMLDivElement | null = null;
  let wasOpen = false;
  const known = untrack(() => new Set(api.views.map((view) => view.id)));
  const reordering = behavior(reorderBehavior, () => ({
    items: "[data-reorder-id]",
    axis: "x" as const,
    line: () => container?.querySelector<HTMLElement>(':scope > [data-part="drop-line"]') ?? null,
    scroller: () => container,
    keys: true,
    onMove: (id: string, beforeId: string | null) => keepFocus(() => api.move(id, beforeId)),
  }));
  const placing = behavior(viewRenameBehavior, () => {
    // 标签随草稿变宽,每次改动都重新量。
    void renaming?.draft;
    void api.views;
    return { id: renaming?.id ?? null };
  });
  const attach: Attachment<HTMLDivElement> = (node) => {
    container = node;
    const stop = reordering(node);
    return () => stop?.();
  };
  const reflowing = behavior(layout.behavior, () => TAB_LAYOUT);
  // `autofocus` 属性只在焦点在 body 上时生效,点标签改名时焦点还在标签上。
  const focusRename: Attachment<HTMLInputElement> = (node) => untrack(() => node.focus());
  // 删掉最后一个视图后内容留到高度收完。
  const saved = $derived(api.views.length > 0);
  let lingering = $state(untrack(() => saved));
  $effect.pre(() => {
    if (saved) lingering = true;
  });
  const collapsing = behavior(collapse.behavior, () => ({
    open: saved,
    tier: "moderate" as const,
    onCloseComplete: () => (lingering = false),
  }));

  // 刚存下的视图立即进入命名。
  $effect(() => {
    const list = api.views;
    const current = api.value;
    untrack(() => {
      const view = list.find((each) => each.id === current);
      if (view && !known.has(view.id)) renaming = { id: view.id, draft: view.name };
      for (const each of list) known.add(each.id);
    });
  });

  const editing = $derived(renaming ? api.views.find((view) => view.id === renaming?.id) : undefined);

  function commit(): void {
    if (!renaming) return;
    const name = renaming.draft.trim();
    if (name) api.rename(renaming.id, name);
    renaming = null;
  }
  function remove(view: DataTableView): void {
    renaming = null;
    const restore = api.remove(view.id);
    onDelete?.(view, restore);
  }
</script>

<div class="zx-data-table-views-collapse" data-part="collapse" {@attach collapsing}>
  <div data-part="collapse-content">
    {#if saved || lingering}
      <div
        class="zx-data-table-views"
        data-zx-size={size}
        style:--zx-dt-gutter={`${api.gutter}px`}
        {@attach attach}
        {@attach placing}
      >
        <Tabs bind:value={() => api.value ?? ALL, (next) => api.open(next === ALL ? null : (next as string))} {size}>
          <TabsList ariaLabel="Saved views" {@attach reflowing}>
            <TabsItem value={ALL} label={firstLabel} />
            {#each api.views as view (view.id)}
              <!-- 改名时标签文字就是草稿,随输入变宽。 -->
              <TabsItem
                value={view.id}
                label={renaming?.id === view.id ? renaming.draft || " " : view.name}
                data-reorder-id={view.id}
                data-renaming={renaming?.id === view.id ? "" : undefined}
                onpointerdown={() => (wasOpen = api.value === view.id)}
                onclick={() => {
                  if (wasOpen) renaming = { id: view.id, draft: view.name };
                  wasOpen = false;
                }}
              />
            {/each}
          </TabsList>
        </Tabs>
        {#if renaming && editing}
          <input
            {@attach focusRename}
            data-part="rename"
            aria-label="View name"
            value={renaming.draft}
            onfocus={(event) => event.currentTarget.select()}
            oninput={(event) => renaming && (renaming = { id: renaming.id, draft: event.currentTarget.value })}
            onblur={(event) => {
              if ((event.relatedTarget as HTMLElement | null)?.dataset.part !== "delete") commit();
            }}
            onkeydown={(event) => {
              if (event.key === "Enter") commit();
              else if (event.key === "Escape") {
                event.stopPropagation();
                renaming = null;
              } else return;
              event.preventDefault();
            }}
          />
          <Tooltip content="Delete view">
            {#snippet child(props)}
              <button
                type="button"
                data-part="delete"
                aria-label="Delete view"
                onpointerdown={(event) => event.preventDefault()}
                onclick={() => editing && remove(editing)}
                {...props}
              >
                <Icon glyph={close} />
              </button>
            {/snippet}
          </Tooltip>
        {/if}
        <div data-part="drop-line" aria-hidden="true"></div>
      </div>
    {/if}
  </div>
</div>
