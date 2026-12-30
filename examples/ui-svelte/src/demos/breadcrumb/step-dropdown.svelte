<script lang="ts">
  import {
    BREADCRUMB_MENU,
    Breadcrumb,
    BreadcrumbButton,
    BreadcrumbItem,
    BreadcrumbLink,
    BreadcrumbList,
    BreadcrumbPage,
    DropdownContent,
    DropdownMenu,
    DropdownTrigger,
    MenuItem,
  } from "@zerx-ui/svelte";

  const sections = ["Components", "Guides", "Design tokens", "Changelog"];

  let section = $state("Components");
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
