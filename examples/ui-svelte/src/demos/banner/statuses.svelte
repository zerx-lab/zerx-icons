<script lang="ts">
  import { Banner, BannerTitle } from "@zerx-ui/svelte";

  const statuses = [
    ["default", "Default"],
    ["info", "Info"],
    ["success", "Success"],
    ["warning", "Warning"],
    ["error", "Error"],
  ] as const;
</script>

<div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: 12px; width: 100%; max-width: 560px">
  {#each ["low", "high"] as const as contrast (contrast)}
    <div style="display: flex; flex-direction: column; gap: 8px">
      <div style="color: var(--zx-muted-foreground); font-size: var(--zx-fs-caption); line-height: var(--zx-lh-caption)">
        {contrast === "low" ? "Low contrast" : "High contrast"}
      </div>
      {#each statuses as [status, label] (status)}
        <Banner {status} {contrast}>
          <BannerTitle>{label}</BannerTitle>
        </Banner>
      {/each}
    </div>
  {/each}
</div>
