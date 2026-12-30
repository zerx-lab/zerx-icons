<script lang="ts">
  import {
    Combobox,
    ComboboxContent,
    ComboboxEmpty,
    ComboboxInput,
    ComboboxList,
  } from "@zerx-ui/svelte";

  const frameworks = ["Next.js", "SvelteKit", "Nuxt", "Remix", "Astro", "SolidStart", "Qwik City", "TanStack Start"];
</script>

<div style="display: flex; justify-content: center; align-items: flex-start; height: 328px">
  <Combobox items={frameworks}>
    <ComboboxInput aria-label="Framework" placeholder="Search frameworks…" style="width: 240px" />
    <ComboboxContent>
      <ComboboxList />
      <ComboboxEmpty>No framework found</ComboboxEmpty>
    </ComboboxContent>
  </Combobox>
</div>
