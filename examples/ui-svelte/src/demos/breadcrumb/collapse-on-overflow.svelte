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

  const steps = ["Home", "Workspace", "Projects", "Design system", "Components", "Breadcrumb"];
  const MIN = 200;
  const MAX = 560;

  let hidden = $state(0);
  let width = $state(420);

  function resize(next: number): void {
    width = Math.min(MAX, Math.max(MIN, next));
  }

  function drag(event: PointerEvent & { currentTarget: HTMLDivElement }): void {
    if (!event.currentTarget.hasPointerCapture(event.pointerId)) return;
    const frame = event.currentTarget.parentElement as HTMLElement;
    resize(event.clientX - frame.getBoundingClientRect().left);
  }

  function nudge(event: KeyboardEvent): void {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    event.preventDefault();
    resize(width + (event.key === "ArrowLeft" ? -16 : 16));
  }
</script>

<div
  style:position="relative"
  style:width="{width}px"
  style="max-width: 100%; padding: 12px 20px 12px 12px; border: 1px dashed var(--zx-border); border-radius: var(--zx-radius-container)"
>
  <Breadcrumb>
    <BreadcrumbList count={steps.length} onHiddenChange={(next) => (hidden = next)}>
      <BreadcrumbItem>
        <BreadcrumbLink href="#home">Home</BreadcrumbLink>
      </BreadcrumbItem>
      {#if hidden > 0}
        <BreadcrumbItem>
          <DropdownMenu>
            <DropdownTrigger openOnHover closeDelay={150}>
              {#snippet child(props)}
                <BreadcrumbButton {...props} label={`Show ${hidden} hidden steps`}>
                  {#snippet icon()}
                    <BreadcrumbEllipsis />
                  {/snippet}
                </BreadcrumbButton>
              {/snippet}
            </DropdownTrigger>
            <DropdownContent class={BREADCRUMB_MENU}>
              {#each steps.slice(1, hidden + 1) as name (name)}
                <MenuItem value={name} label={name} />
              {/each}
            </DropdownContent>
          </DropdownMenu>
        </BreadcrumbItem>
      {/if}
      {#each steps.slice(hidden + 1, -1) as name (name)}
        <BreadcrumbItem>
          <BreadcrumbLink href={`#${name}`}>{name}</BreadcrumbLink>
        </BreadcrumbItem>
      {/each}
      <BreadcrumbItem>
        <BreadcrumbPage>Breadcrumb</BreadcrumbPage>
      </BreadcrumbItem>
    </BreadcrumbList>
  </Breadcrumb>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <div
    role="separator"
    aria-orientation="vertical"
    aria-label="Resize frame"
    aria-valuenow={width}
    aria-valuemin={MIN}
    aria-valuemax={MAX}
    tabindex="0"
    onpointerdown={(event) => event.currentTarget.setPointerCapture(event.pointerId)}
    onpointermove={drag}
    onkeydown={nudge}
    style="position: absolute; top: 0; bottom: 0; right: -6px; width: 12px; cursor: col-resize; touch-action: none; display: flex; align-items: center; justify-content: center"
  >
    <span style="width: 4px; height: 24px; border-radius: 2px; background: var(--zx-neutral)"></span>
  </div>
</div>
