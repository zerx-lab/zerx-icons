<script lang="ts">
  import {
    Combobox,
    ComboboxContent,
    ComboboxEmpty,
    ComboboxInput,
    ComboboxItem,
    ComboboxList,
  } from "@zerx-ui/svelte";

  const zones = [
    "Honolulu",
    "Anchorage",
    "Los Angeles",
    "Vancouver",
    "Denver",
    "Mexico City",
    "Chicago",
    "New York",
    "Toronto",
    "São Paulo",
    "Reykjavík",
    "London",
    "Lisbon",
    "Berlin",
    "Madrid",
    "Cairo",
    "Nairobi",
    "Dubai",
    "Mumbai",
    "Bangkok",
    "Singapore",
    "Shanghai",
    "Tokyo",
    "Sydney",
    "Auckland",
  ];
</script>

{#snippet globe()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path d="M12 4a8 8 0 1 1 0 16a8 8 0 1 1 0-16zM4 12h16M12 4c3 3 3 13 0 16M12 4c-3 3-3 13 0 16" />
  </svg>
{/snippet}

<div style="display: flex; justify-content: center; align-items: flex-start; height: 388px">
  <Combobox items={zones}>
    <ComboboxInput aria-label="Time zone" placeholder="Search time zones…" style="width: 240px" />
    <ComboboxContent>
      <ComboboxList>
        {#snippet renderItem(item)}
          <ComboboxItem value={item.value} icon={globe} />
        {/snippet}
      </ComboboxList>
      <ComboboxEmpty>No time zone found</ComboboxEmpty>
    </ComboboxContent>
  </Combobox>
</div>
