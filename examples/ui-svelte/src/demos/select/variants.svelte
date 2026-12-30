<script lang="ts">
  import { Select, SelectContent, SelectItem, SelectTrigger, type SelectVariant } from "@zerx-ui/svelte";

  const variants: SelectVariant[] = ["bordered", "borderless"];
</script>

<div style="display: flex; flex-wrap: wrap; justify-content: center; align-items: flex-start; gap: 16px; height: 188px">
  {#each variants as variant (variant)}
    <Select defaultValue="weekly">
      <SelectTrigger {variant} aria-label={`Digest frequency, ${variant}`} style="width: 180px" />
      <SelectContent>
        <SelectItem value="daily" label="Daily" />
        <SelectItem value="weekly" label="Weekly" />
        <SelectItem value="monthly" label="Monthly" />
      </SelectContent>
    </Select>
  {/each}
</div>
