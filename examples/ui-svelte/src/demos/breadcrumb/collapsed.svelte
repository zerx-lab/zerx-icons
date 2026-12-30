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
  } from "@zerx-ui/svelte";

  const hidden = ["Workspace", "Projects", "Design system"];
</script>

<Breadcrumb>
  <BreadcrumbList>
    <BreadcrumbItem>
      <BreadcrumbLink href="#home">Home</BreadcrumbLink>
    </BreadcrumbItem>
    <BreadcrumbItem>
      <DropdownMenu>
        <DropdownTrigger openOnHover closeDelay={150}>
          {#snippet child(props)}
            <BreadcrumbButton {...props} label="Show 3 hidden steps">
              {#snippet icon()}
                <BreadcrumbEllipsis />
              {/snippet}
            </BreadcrumbButton>
          {/snippet}
        </DropdownTrigger>
        <DropdownContent class={BREADCRUMB_MENU}>
          {#each hidden as name (name)}
            <MenuItem value={name} label={name} />
          {/each}
        </DropdownContent>
      </DropdownMenu>
    </BreadcrumbItem>
    <BreadcrumbItem>
      <BreadcrumbLink href="#components">Components</BreadcrumbLink>
    </BreadcrumbItem>
    <BreadcrumbItem>
      <BreadcrumbPage>Breadcrumb</BreadcrumbPage>
    </BreadcrumbItem>
  </BreadcrumbList>
</Breadcrumb>
