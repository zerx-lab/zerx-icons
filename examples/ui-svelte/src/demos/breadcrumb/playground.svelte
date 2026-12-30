<script lang="ts">
  import {
    BREADCRUMB_MENU,
    Breadcrumb,
    BreadcrumbButton,
    BreadcrumbEllipsis,
    BreadcrumbItem,
    BreadcrumbLink,
    BreadcrumbList,
    BreadcrumbPage,
    DropdownContent,
    DropdownMenu,
    DropdownTrigger,
    MenuItem,
    Tooltip,
  } from "@zerx-ui/svelte";

  let {
    steps = "6",
    collapse = "overflow",
    reveal = "menu",
    separator = "chevron",
    icons = false,
    stepDropdown = true,
    openOnHover = true,
    longName = false,
  }: {
    steps?: "2" | "3" | "4" | "5" | "6";
    collapse?: "never" | "overflow" | "always";
    reveal?: "menu" | "expand";
    separator?: "chevron" | "slash";
    icons?: boolean;
    stepDropdown?: boolean;
    openOnHover?: boolean;
    longName?: boolean;
  } = $props();

  const names = ["Home", "Workspace", "Projects", "Design system", "Components", "Breadcrumb"];
  const siblings = ["Components", "Guides", "Design tokens"];
  const long = "Quarterly planning and roadmap review for the platform team";

  let measured = $state(0);
  let expanded = $state(false);
  let open = $state(false);
  let sibling = $state("Components");

  const count = $derived(Number(steps));
  // 首页加上最后 count - 1 步。
  const path = $derived.by(() => {
    const list = [names[0] as string, ...names.slice(names.length - count + 1)];
    if (longName && count > 2) list[count - 2] = long;
    return list;
  });
  const hidden = $derived(
    expanded || collapse === "never" ? 0 : collapse === "always" ? Math.max(0, count - 3) : measured,
  );
  const middle = $derived(path.slice(hidden + 1, -1));
</script>

{#snippet folder()}
  <svg
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.5"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
  >
    <path d="M4 7a2 2 0 0 1 2-2h4l2 2h6a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z" />
  </svg>
{/snippet}

{#snippet dotsIcon()}
  <BreadcrumbEllipsis />
{/snippet}

{#snippet ellipsis(props: Record<string | symbol, unknown>)}
  <BreadcrumbButton
    {...props}
    label={`Show ${hidden} hidden steps`}
    icon={dotsIcon}
    onclick={reveal === "expand" ? () => (expanded = true) : undefined}
  />
{/snippet}

<!-- 换设置时重建,展开状态与测量从头来。 -->
{#key `${steps}-${collapse}-${reveal}`}
  <div style="width: 360px; max-width: 100%">
    <Breadcrumb separator={separator === "slash" ? "/" : undefined}>
      <BreadcrumbList
        count={collapse === "overflow" && !expanded ? count : undefined}
        onHiddenChange={(next) => (measured = next)}
      >
        <BreadcrumbItem>
          <BreadcrumbLink href="#home" icon={icons ? folder : undefined}>{path[0]}</BreadcrumbLink>
        </BreadcrumbItem>
        {#if hidden > 0}
          <BreadcrumbItem>
            {#if reveal === "expand"}
              {@render ellipsis({})}
            {:else}
              <DropdownMenu bind:open>
                <Tooltip content={`${hidden} hidden steps`} side="bottom" open={openOnHover || open ? false : undefined}>
                  {#snippet child(tip)}
                    <DropdownTrigger {...tip} {openOnHover} closeDelay={150}>
                      {#snippet child(props)}
                        {@render ellipsis(props)}
                      {/snippet}
                    </DropdownTrigger>
                  {/snippet}
                </Tooltip>
                <DropdownContent class={BREADCRUMB_MENU}>
                  {#each path.slice(1, hidden + 1) as name (name)}
                    <MenuItem value={name} label={name} />
                  {/each}
                </DropdownContent>
              </DropdownMenu>
            {/if}
          </BreadcrumbItem>
        {/if}
        {#each middle as name, index (name)}
          <BreadcrumbItem>
            {#if stepDropdown && index === middle.length - 1}
              <DropdownMenu>
                <DropdownTrigger {openOnHover} closeDelay={150}>
                  {#snippet child(props)}
                    <BreadcrumbButton {...props} icon={icons ? folder : undefined}>
                      {name === "Components" ? sibling : name}
                    </BreadcrumbButton>
                  {/snippet}
                </DropdownTrigger>
                <DropdownContent class={BREADCRUMB_MENU}>
                  {#each siblings as option (option)}
                    <MenuItem
                      value={option}
                      label={option}
                      checked={option === sibling}
                      onSelect={() => (sibling = option)}
                    />
                  {/each}
                </DropdownContent>
              </DropdownMenu>
            {:else}
              <BreadcrumbLink href={`#${name}`} icon={icons ? folder : undefined}>{name}</BreadcrumbLink>
            {/if}
          </BreadcrumbItem>
        {/each}
        <BreadcrumbItem>
          <BreadcrumbPage icon={icons ? folder : undefined}>{path[count - 1]}</BreadcrumbPage>
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
  </div>
{/key}
