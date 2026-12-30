<script lang="ts">
  import { Tabs, TabsItem, TabsList, TabsPanel } from "@zerx-ui/svelte";

  const views = [
    ["overview", "Overview"],
    ["activity", "Activity"],
    ["starred", "Starred"],
    ["members", "Members"],
  ] as const;
</script>

<Tabs defaultValue="overview">
  <div style="display: flex; flex-direction: column; gap: 16px; max-width: 100%">
    <TabsList ariaLabel="Workspace views">
      {#each views as [value, label] (value)}
        <TabsItem {value} {label} />
      {/each}
    </TabsList>
    {#each views as [value, label] (value)}
      <TabsPanel {value}>
        <div
          style="padding-inline: 12px; font-size: var(--zx-fs-body); line-height: var(--zx-lh-body); color: var(--zx-muted-foreground)"
        >
          Showing the {label} panel.
        </div>
      </TabsPanel>
    {/each}
  </div>
</Tabs>
