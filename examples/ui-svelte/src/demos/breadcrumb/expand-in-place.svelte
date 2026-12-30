<script lang="ts">
  import {
    Breadcrumb,
    BreadcrumbButton,
    BreadcrumbEllipsis,
    BreadcrumbItem,
    BreadcrumbLink,
    BreadcrumbList,
    BreadcrumbPage,
    Button,
  } from "@zerx-ui/svelte";

  const hidden = ["Workspace", "Projects", "Design system"];

  let expanded = $state(false);
  let nav = $state<HTMLElement | null>(null);

  // 展开后焦点交给第一个露出来的链接。
  $effect(() => {
    if (expanded) nav?.querySelectorAll("a")[1]?.focus();
  });
</script>

<div style="display: flex; flex-direction: column; align-items: center; gap: 12px">
  <Breadcrumb bind:ref={nav}>
    <BreadcrumbList>
      <BreadcrumbItem>
        <BreadcrumbLink href="#home">Home</BreadcrumbLink>
      </BreadcrumbItem>
      {#if expanded}
        {#each hidden as name (name)}
          <BreadcrumbItem>
            <BreadcrumbLink href={`#${name}`}>{name}</BreadcrumbLink>
          </BreadcrumbItem>
        {/each}
      {:else}
        <BreadcrumbItem>
          <BreadcrumbButton label="Show 3 hidden steps" onclick={() => (expanded = true)}>
            {#snippet icon()}
              <BreadcrumbEllipsis />
            {/snippet}
          </BreadcrumbButton>
        </BreadcrumbItem>
      {/if}
      <BreadcrumbItem>
        <BreadcrumbLink href="#components">Components</BreadcrumbLink>
      </BreadcrumbItem>
      <BreadcrumbItem>
        <BreadcrumbPage>Breadcrumb</BreadcrumbPage>
      </BreadcrumbItem>
    </BreadcrumbList>
  </Breadcrumb>
  <Button variant="ghost" size="compact" disabled={!expanded} onClick={() => (expanded = false)}>Collapse path</Button>
</div>
