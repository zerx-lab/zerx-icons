<script lang="ts">
  import {
    Button,
    canCreate,
    createItemLabel,
    Dropdown,
    DropdownContent,
    DropdownEmpty,
    DropdownLabel,
    DropdownMenu,
    DropdownSearch,
    DropdownSeparator,
    DropdownSub,
    DropdownSubContent,
    DropdownSubTrigger,
    DropdownTrigger,
    filterByQuery,
    MenuItem,
  } from "@zerx-ui/svelte";

  let {
    mode = "menu",
    selection = "single",
    search = false,
    creatable = false,
    icons = true,
    groups = false,
    disabledRow = false,
    submenu = true,
  }: {
    mode?: "menu" | "inline";
    selection?: "single" | "multiple" | "none";
    search?: boolean;
    creatable?: boolean;
    icons?: boolean;
    groups?: boolean;
    disabledRow?: boolean;
    submenu?: boolean;
  } = $props();

  let items = $state(["Overview", "Activity", "Members", "Settings"]);
  let picked = $state(["Overview"]);
  let query = $state("");
  const multiple = $derived(selection === "multiple");
  const matches = $derived(search ? filterByQuery(items, query, (item) => item) : items);
  const creating = $derived(search && creatable && canCreate(query, items));

  function pick(item: string) {
    if (!multiple) picked = [item];
    else picked = picked.includes(item) ? picked.filter((other) => other !== item) : [...picked, item];
  }

  function create() {
    const item = query.trim();
    items.push(item);
    picked = multiple ? [...picked, item] : [item];
    query = "";
  }
</script>

{#snippet file()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path d="M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18" />
  </svg>
{/snippet}

{#snippet plus()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path d="M12 5v14M5 12h14" />
  </svg>
{/snippet}

{#snippet share()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path d="M12 4v12M7 9l5-5 5 5M5 20h14" />
  </svg>
{/snippet}

{#snippet rows()}
  {#if search}
    <DropdownSearch bind:value={query} />
  {/if}
  {#if groups}
    <DropdownLabel>Workspace</DropdownLabel>
  {/if}
  {#each matches as item, index (item)}
    <MenuItem
      value={item}
      label={item}
      icon={icons ? file : undefined}
      checked={selection === "none" ? undefined : picked.includes(item)}
      disabled={disabledRow && index === 1}
      onSelect={() => pick(item)}
    />
  {/each}
  {#if creating}
    <MenuItem value="create" label={createItemLabel(query)} icon={plus} closeOnClick={!multiple} onSelect={create} />
  {/if}
  {#if matches.length === 0 && !creating}
    <DropdownEmpty>No results</DropdownEmpty>
  {/if}
  {#if submenu}
    <DropdownSeparator />
    {#if groups}
      <DropdownLabel>More</DropdownLabel>
    {/if}
    <DropdownSub>
      <DropdownSubTrigger value="share" label="Share" icon={icons ? share : undefined} />
      <DropdownSubContent>
        <MenuItem value="link" label="Copy link" />
        <MenuItem value="email" label="Email" />
      </DropdownSubContent>
    </DropdownSub>
  {/if}
{/snippet}

{#if mode === "inline"}
  <Dropdown aria-label="Pages" {multiple}>
    {@render rows()}
  </Dropdown>
{:else}
  <div style="display: flex; justify-content: center; align-items: flex-start; height: 548px">
    <DropdownMenu>
      <DropdownTrigger>
        {#snippet child(props)}
          <Button {...props} variant="secondary">Open menu</Button>
        {/snippet}
      </DropdownTrigger>
      <DropdownContent {multiple}>
        {@render rows()}
      </DropdownContent>
    </DropdownMenu>
  </div>
{/if}
