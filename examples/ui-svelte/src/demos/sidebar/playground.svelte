<script lang="ts">
  import { chevronRight, dots, filter, pin, plus, search, type Glyph } from "@zerx-ui/core/glyphs";
  import {
    Sidebar,
    SidebarContent,
    SidebarFooter,
    SidebarGroup,
    SidebarGroupAction,
    SidebarGroupActions,
    SidebarGroupLabel,
    SidebarHeader,
    SidebarMenu,
    SidebarMenuAction,
    SidebarMenuActions,
    SidebarMenuBadge,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarMenuSkeleton,
    SidebarMenuSub,
    SidebarMenuSubButton,
    SidebarMenuSubItem,
  } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";
  import Callouts from "./_Callouts.svelte";
  import Frame from "./_Frame.svelte";
  import Page from "./_Page.svelte";
  import IconAction from "./_IconAction.svelte";
  import { glyphs } from "./_shared.ts";
  import UserRow from "./_UserRow.svelte";
  import Workspace from "./_Workspace.svelte";

  type Count = "0" | "1" | "2" | "3";

  let {
    variant = "inset",
    side = "left",
    peek = "none",
    state: view = "opened",
    headerPrimary = "dropdown",
    headerStack = "vertical",
    headerActions = "1",
    sectionsCollapsible = true,
    sectionActions = "1",
    level1 = "threads",
    level1Children = false,
    level1Actions = "1",
    level1Badges = false,
    level2Icon = true,
    level2Actions = "1",
    level2Badges = true,
    footerPrimary = "dropdown",
    footerStack = "horizontal",
    footerActions = "2",
    footerCallout = "none",
  }: {
    variant?: "sidebar" | "floating" | "inset";
    side?: "left" | "right";
    peek?: "none" | "hover" | "click";
    state?: "opened" | "closed" | "loading";
    headerPrimary?: "dropdown" | "logo" | "none";
    headerStack?: "horizontal" | "vertical";
    headerActions?: "0" | "1" | "2";
    sectionsCollapsible?: boolean;
    sectionActions?: Count;
    level1?: "menu" | "threads";
    level1Children?: boolean;
    level1Actions?: Count;
    level1Badges?: boolean;
    level2Icon?: boolean;
    level2Actions?: Count;
    level2Badges?: boolean;
    footerPrimary?: "dropdown" | "none";
    footerStack?: "horizontal" | "vertical";
    footerActions?: "0" | "1" | "2";
    footerCallout?: "none" | "inline" | "banner";
  } = $props();

  const actions = [
    { label: "Pin", glyph: pin },
    { label: "Filter", glyph: filter },
    { label: "More", glyph: dots },
  ];

  const sections = [
    {
      name: "Workspace",
      rows: [
        { name: "Home", icon: glyphs.home, status: "idle" },
        { name: "Inbox", icon: glyphs.inbox, status: "unread" },
        { name: "Analytics", icon: glyphs.chart, status: "idle" },
      ],
    },
    {
      name: "Projects",
      rows: [
        { name: "Website redesign", icon: glyphs.folder, status: "unread" },
        { name: "Billing migration", icon: glyphs.folder, status: "idle" },
        { name: "Customer research", icon: glyphs.folder, status: "idle" },
      ],
    },
  ] as const;

  const children = ["Overview", "Activity"];

  let current = $state("Home");
  const loading = $derived(view === "loading");
  const headerButtons = $derived(
    [
      { label: "Search", glyph: search },
      { label: "New page", glyph: plus },
    ].slice(0, Number(headerActions)),
  );
  const footerButtons = $derived(
    [
      { label: "Invite people", glyph: glyphs.users },
      { label: "Favorites", glyph: glyphs.star },
    ].slice(0, Number(footerActions)),
  );
</script>

{#snippet iconActions(buttons: readonly { label: string; glyph: Glyph }[])}
  {#each buttons as button (button.label)}
    <IconAction label={button.label} glyph={button.glyph} />
  {/each}
{/snippet}

{#snippet menuActions(list: readonly { label: string; glyph: Glyph }[])}
  {#each list as action (action.label)}
    <SidebarMenuAction label={action.label}>
      <Icon glyph={action.glyph} />
    </SidebarMenuAction>
  {/each}
{/snippet}

{#snippet rowActions(list: typeof actions)}
  {#if list.length === 1}
    {@render menuActions(list)}
  {:else if list.length > 1}
    <SidebarMenuActions>{@render menuActions(list)}</SidebarMenuActions>
  {/if}
{/snippet}

{#snippet primary()}
  {#if headerPrimary === "dropdown"}
    <Workspace />
  {:else if headerPrimary === "logo"}
    <!-- 没有菜单时是不可交互的标志行。 -->
    <div data-part="workspace">
      <div
        style="display: flex; align-items: center; height: 32px; padding-inline-start: 32px; font-weight: var(--zx-fw-semibold); font-variation-settings: 'opsz' var(--zx-opsz-semibold)"
      >
        Northwind
      </div>
      <span data-part="workspace-mark" aria-hidden="true">N</span>
    </div>
  {/if}
{/snippet}

{#snippet chevron()}
  <span data-part="row-chevron" data-open="" aria-hidden="true">
    <Icon glyph={chevronRight} />
  </span>
{/snippet}

{#snippet bookIcon()}
  <Icon glyph={glyphs.book} />
{/snippet}

{#key view}
  <Frame {peek} defaultOpen={view !== "closed"}>
    <Sidebar {side} {variant}>
      <SidebarHeader>
        {#if headerStack === "horizontal"}
          <div data-part="bar">
            {#if headerPrimary === "none"}<span></span>{:else}{@render primary()}{/if}
            <SidebarGroupActions>{@render iconActions(headerButtons)}</SidebarGroupActions>
          </div>
        {:else}
          {@render primary()}
          {#if headerButtons.length > 0}
            <SidebarGroupActions>{@render iconActions(headerButtons)}</SidebarGroupActions>
          {/if}
        {/if}
      </SidebarHeader>
      <SidebarContent>
        {#each sections as section (section.name)}
          <SidebarGroup collapsible={sectionsCollapsible}>
            {#snippet header()}
              <SidebarGroupLabel>{section.name}</SidebarGroupLabel>
              {#if sectionActions === "1"}
                <SidebarGroupAction label="Add">
                  <Icon glyph={plus} />
                </SidebarGroupAction>
              {/if}
              {#if Number(sectionActions) > 1}
                <SidebarGroupActions>
                  {@render iconActions(actions.slice(0, Number(sectionActions)))}
                </SidebarGroupActions>
              {/if}
            {/snippet}
            <SidebarMenu>
              {#each section.rows as row, index (row.name)}
                {#snippet rowIcon()}
                  <Icon glyph={row.icon} />
                {/snippet}
                <SidebarMenuItem>
                  {#if loading}
                    <SidebarMenuSkeleton showIcon={level1 === "menu"} />
                  {:else}
                    <SidebarMenuButton
                      icon={level1 === "menu" ? rowIcon : undefined}
                      status={level1 === "menu" ? undefined : row.status}
                      trailing={level1Children && index === 0 ? chevron : undefined}
                      isActive={current === row.name}
                      onclick={() => (current = row.name)}
                    >
                      {row.name}
                    </SidebarMenuButton>
                    {#if level1Badges}<SidebarMenuBadge>{index * 3 + 2}</SidebarMenuBadge>{/if}
                    {@render rowActions(actions.slice(0, Number(level1Actions)))}
                    {#if level1Children && index === 0}
                      <SidebarMenuSub>
                        {#each children as name, child (name)}
                          <SidebarMenuSubItem>
                            <SidebarMenuSubButton
                              icon={level2Icon ? bookIcon : undefined}
                              isActive={current === `${row.name}/${name}`}
                              onclick={() => (current = `${row.name}/${name}`)}
                            >
                              {name}
                            </SidebarMenuSubButton>
                            {#if level2Badges}<SidebarMenuBadge>{child + 1}</SidebarMenuBadge>{/if}
                            {@render rowActions(actions.slice(0, Number(level2Actions)))}
                          </SidebarMenuSubItem>
                        {/each}
                      </SidebarMenuSub>
                    {/if}
                  {/if}
                </SidebarMenuItem>
              {/each}
            </SidebarMenu>
          </SidebarGroup>
        {/each}
      </SidebarContent>
      <SidebarFooter>
        {#if footerCallout !== "none"}
          {#key footerCallout}
            <Callouts banner={footerCallout === "banner"} />
          {/key}
        {/if}
        {#if footerStack === "horizontal"}
          <div data-part="bar">
            {#if footerPrimary === "dropdown"}<UserRow />{:else}<span></span>{/if}
            <SidebarGroupActions>{@render iconActions(footerButtons)}</SidebarGroupActions>
          </div>
        {:else}
          {#if footerButtons.length > 0}
            <SidebarGroupActions>{@render iconActions(footerButtons)}</SidebarGroupActions>
          {/if}
          {#if footerPrimary === "dropdown"}<UserRow />{/if}
        {/if}
      </SidebarFooter>
    </Sidebar>
    <Page title={current} />
  </Frame>
{/key}
