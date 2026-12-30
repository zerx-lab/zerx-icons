<script lang="ts">
  import { sidebarPart } from "@zerx-ui/core/sidebar";
  import { SidebarInset, SidebarTrigger } from "@zerx-ui/svelte";

  /** 主区:顶栏里的开关按钮加几块占位内容。 */
  let { title, note }: { title: string; note?: string } = $props();
</script>

<SidebarInset>
  <div {...sidebarPart("topbar")}>
    <SidebarTrigger />
    <span>{title}</span>
  </div>
  <div style="display: grid; gap: 12px; padding: 8px 16px 16px">
    {#if note}<p style="margin: 0; color: var(--zx-muted-foreground)">{note}</p>{/if}
    {#each [88, 160, 120] as height (height)}
      <div style="height: {height}px; border-radius: var(--zx-radius-container); background: var(--zx-hover)"></div>
    {/each}
  </div>
</SidebarInset>
