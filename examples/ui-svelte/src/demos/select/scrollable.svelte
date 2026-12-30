<script lang="ts">
  import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
  } from "@zerx-ui/svelte";

  const zones = [
    "Honolulu",
    "Anchorage",
    "Los Angeles",
    "Denver",
    "Chicago",
    "New York",
    "São Paulo",
    "London",
    "Berlin",
    "Cairo",
    "Dubai",
    "Mumbai",
    "Bangkok",
    "Singapore",
    "Tokyo",
    "Auckland",
  ];
</script>

<div style="display: flex; justify-content: center; align-items: flex-start; height: 388px">
  <Select>
    <SelectTrigger aria-label="Time zone" placeholder="Select a time zone" style="width: 220px" />
    <SelectContent>
      {#each zones as zone (zone)}
        <SelectItem value={zone} label={zone} />
      {/each}
    </SelectContent>
  </Select>
</div>
