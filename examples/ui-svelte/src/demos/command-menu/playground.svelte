<script lang="ts">
  import {
    Button,
    CommandMenu,
    CommandMenuDialog,
    CommandMenuEmpty,
    CommandMenuFilters,
    CommandMenuFooter,
    CommandMenuInput,
    CommandMenuList,
    CommandMenuTabs,
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
    type CommandMenuItemData,
  } from "@zerx-ui/svelte";
  import { icons, panel } from "./shared.ts";

  let {
    shortcut = "mod+k",
    descriptions = true,
    shortcuts = true,
    suggestions = true,
    tabs = true,
    filters = false,
    footer = true,
  }: {
    shortcut?: string;
    descriptions?: boolean;
    shortcuts?: boolean;
    suggestions?: boolean;
    tabs?: boolean;
    filters?: boolean;
    footer?: boolean;
  } = $props();

  const all: (CommandMenuItemData & { group: string })[] = [
    { value: "new-file", label: "New file", description: "In this project", shortcut: "mod+n", group: "Project", icon: icons.file },
    { value: "search", label: "Search files", description: "By name or content", shortcut: "mod+shift+f", group: "Project", icon: icons.search },
    { value: "invite", label: "Invite teammate", description: "By email", group: "Workspace", icon: icons.user },
    { value: "theme", label: "Toggle theme", description: "Light or dark", shortcut: "mod+shift+l", group: "Workspace", icon: icons.theme },
  ];

  const sections = [
    { value: "all", label: "All" },
    { value: "project", label: "Project" },
    { value: "workspace", label: "Workspace" },
  ];

  const recent = ["search", "theme"];

  let open = $state(false);
  let tab = $state("all");
  let order = $state("default");
  const visible = $derived.by(() => {
    const list = all
      .filter((item) => !tabs || tab === "all" || item.group.toLowerCase() === tab)
      .map((item) => ({
        ...item,
        description: descriptions ? item.description : undefined,
        shortcut: shortcuts ? item.shortcut : undefined,
      }));
    if (filters && order === "name") list.sort((a, b) => a.label.localeCompare(b.label));
    return list;
  });
</script>

{#snippet sort()}
  {#if filters}
    <CommandMenuFilters>
      <Select bind:value={order} size="compact">
        <SelectTrigger variant="borderless" aria-label="Sort by" />
        <SelectContent>
          <SelectItem value="default" label="Default order" />
          <SelectItem value="name" label="Name" />
        </SelectContent>
      </Select>
    </CommandMenuFilters>
  {/if}
{/snippet}

{#snippet menu()}
  <CommandMenu items={visible} suggestions={suggestions ? recent : []}>
    <CommandMenuInput />
    {#if tabs}
      <CommandMenuTabs tabs={sections} bind:value={tab}>
        {@render sort()}
      </CommandMenuTabs>
    {:else}
      {@render sort()}
    {/if}
    <CommandMenuList>
      <CommandMenuEmpty>No matching action</CommandMenuEmpty>
    </CommandMenuList>
    {#if footer}<CommandMenuFooter />{/if}
  </CommandMenu>
{/snippet}

<div style="display: flex; flex-direction: column; align-items: center; gap: 16px; width: 100%">
  <div style={panel}>{@render menu()}</div>
  <Button variant="secondary" {shortcut} onClick={() => (open = true)}>Open in a dialog</Button>
  <CommandMenuDialog bind:open {shortcut}>
    {@render menu()}
  </CommandMenuDialog>
</div>
