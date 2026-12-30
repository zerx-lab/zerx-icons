<script lang="ts" generics="Row">
  import { selectionBarBehavior } from "@zerx-ui/core/data-table";
  import { close } from "@zerx-ui/core/glyphs";
  import { kbdGroupCaps } from "@zerx-ui/core/kbd";
  import { untrack } from "svelte";
  import { behavior, createPresence, mergeProps } from "./adapter.svelte";
  import Button from "./Button.svelte";
  import type { CommandMenuItemData } from "./command-menu";
  import CommandMenu from "./CommandMenu.svelte";
  import CommandMenuDialog from "./CommandMenuDialog.svelte";
  import CommandMenuEmpty from "./CommandMenuEmpty.svelte";
  import CommandMenuFooter from "./CommandMenuFooter.svelte";
  import CommandMenuInput from "./CommandMenuInput.svelte";
  import CommandMenuItem from "./CommandMenuItem.svelte";
  import CommandMenuList from "./CommandMenuList.svelte";
  import type { DataTableSelectionBarProps } from "./data-table";
  import Icon from "./Icon.svelte";
  import Portal from "./Portal.svelte";
  import { useMacPlatform } from "./shortcut.svelte";
  import Tooltip from "./Tooltip.svelte";

  let { table, actions, shortcut = "mod+k", placeholder, size }: DataTableSelectionBarProps<Row> = $props();

  const selected = $derived(table.selectedTop);
  const count = $derived(selected.length);
  // 退场期间保留最后的数字。
  let shown = $state(untrack(() => count));
  $effect.pre(() => {
    if (count > 0) shown = count;
  });
  const mac = useMacPlatform();
  let inView = $state(false);
  let menu = $state(false);
  let byPointer = false;
  const presence = createPresence(
    () => count > 0 && inView,
    () => ({ kind: "popup", tier: "moderate", side: "top", distance: 8 }),
  );
  const bar = behavior(selectionBarBehavior, () => ({
    anchor: () => table.wiring.element,
    onVisibleChange: (next) => {
      inView = next;
    },
    count: shown,
  }));

  const items = $derived(
    typeof actions === "function" ? (count > 0 ? actions(selected.map((node) => node.row)) : []) : actions,
  );
  const noun = $derived(shown === 1 ? "row" : "rows");
  const digits = $derived([...String(shown)]);

  function setMenuOpen(next: boolean): void {
    menu = next;
    if (next || !byPointer) return;
    byPointer = false;
    // 鼠标打开的:焦点回表格当前的行,不回 Actions 按钮。
    requestAnimationFrame(() =>
      requestAnimationFrame(() => table.wiring.element?.querySelector<HTMLElement>('tbody tr[tabindex="0"]')?.focus()),
    );
  }
</script>

{#snippet option(item: CommandMenuItemData)}
  <CommandMenuItem
    value={item.value}
    label={item.label}
    icon={item.icon}
    destructive={item.destructive}
    disabled={item.disabled}
    onSelect={item.onSelect}
  />
{/snippet}

{#if count > 0 || presence.mounted}
  <Portal>
    <div class="zx-data-table-selection" data-zx-size={size} {@attach bar}>
      {#if presence.mounted}
        <!-- svelte-ignore a11y_interactive_supports_focus -->
        <div
          data-part="bar"
          role="toolbar"
          aria-label="Selected rows"
          onkeydown={(event) => {
            if (event.key !== "Escape" || menu) return;
            event.preventDefault();
            event.stopPropagation();
            table.clearSelection();
          }}
          {@attach presence.attach}
        >
          <span data-part="count" aria-hidden="true">
            {#each digits as digit, index (digits.length - index)}<span data-part="digit">{digit}</span>{/each} selected
          </span>
          <span data-part="sr" aria-live="polite">{shown} selected</span>
          {#if items}
            <Button
              variant="ghost"
              shortcut={shortcut ? kbdGroupCaps(shortcut, mac.current) : undefined}
              onclick={(event) => {
                byPointer = event.detail > 0;
                menu = true;
              }}
            >
              Actions
            </Button>
          {/if}
          <Tooltip content="Clear selection" shortcut="escape">
            {#snippet child(props)}
              <Button
                {...mergeProps(props, { "aria-label": "Clear selection" })}
                variant="ghost"
                size="icon"
                onClick={table.clearSelection}
              >
                <Icon glyph={close} />
              </Button>
            {/snippet}
          </Tooltip>
        </div>
      {/if}
    </div>
    {#if items}
      <CommandMenuDialog
        bind:open={() => menu, (next) => setMenuOpen(!!next)}
        shortcut={count > 0 ? shortcut : null}
        title="Selection actions"
        description={`Actions for the ${shown} selected ${noun}.`}
      >
        <CommandMenu {items}>
          <CommandMenuInput placeholder={placeholder ?? `Act on ${shown} ${noun}…`} />
          <CommandMenuList renderItem={option} />
          <CommandMenuEmpty>No action matches.</CommandMenuEmpty>
          <CommandMenuFooter />
        </CommandMenu>
      </CommandMenuDialog>
    {/if}
  </Portal>
{/if}
