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

  const hidden = ["Workspace", "Projects", "Design system"];
  const sections = ["Components", "Guides", "Design tokens"];

  let open = $state(false);
  let section = $state("Components");
</script>

<Breadcrumb>
  <BreadcrumbList>
    <BreadcrumbItem>
      <BreadcrumbLink href="#home">Home</BreadcrumbLink>
    </BreadcrumbItem>
    <BreadcrumbItem>
      <DropdownMenu bind:open>
        <Tooltip content="3 hidden steps" side="bottom" open={open ? false : undefined}>
          {#snippet child(tip)}
            <DropdownTrigger {...tip}>
              {#snippet child(props)}
                <BreadcrumbButton {...props} label="Show 3 hidden steps">
                  {#snippet icon()}
                    <BreadcrumbEllipsis />
                  {/snippet}
                </BreadcrumbButton>
              {/snippet}
            </DropdownTrigger>
          {/snippet}
        </Tooltip>
        <DropdownContent class={BREADCRUMB_MENU}>
          {#each hidden as name (name)}
            <MenuItem value={name} label={name} />
          {/each}
        </DropdownContent>
      </DropdownMenu>
    </BreadcrumbItem>
    <BreadcrumbItem>
      <DropdownMenu>
        <DropdownTrigger>
          {#snippet child(props)}
            <BreadcrumbButton {...props}>{section}</BreadcrumbButton>
          {/snippet}
        </DropdownTrigger>
        <DropdownContent class={BREADCRUMB_MENU}>
          {#each sections as name (name)}
            <MenuItem value={name} label={name} checked={name === section} onSelect={() => (section = name)} />
          {/each}
        </DropdownContent>
      </DropdownMenu>
    </BreadcrumbItem>
    <BreadcrumbItem>
      <BreadcrumbPage>Breadcrumb</BreadcrumbPage>
    </BreadcrumbItem>
  </BreadcrumbList>
</Breadcrumb>
