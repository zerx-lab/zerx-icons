<script lang="ts">
  import {
    Combobox,
    ComboboxChips,
    ComboboxContent,
    ComboboxEmpty,
    ComboboxInput,
    ComboboxList,
    type ComboboxVariant,
  } from "@zerx-ui/svelte";

  let {
    multiple = true,
    creatable = false,
    hideSelected = false,
    variant = "bordered",
    icon = false,
    clearable = false,
    error = false,
    disabled = false,
  }: {
    multiple?: boolean;
    creatable?: boolean;
    hideSelected?: boolean;
    variant?: ComboboxVariant;
    icon?: boolean;
    clearable?: boolean;
    error?: boolean;
    disabled?: boolean;
  } = $props();

  let items = $state(["Design", "Engineering", "Marketing", "Sales", "Support"]);
  function create(query: string) {
    items = [...items, query];
    return { value: query, label: query };
  }
  const Field = $derived(multiple ? ComboboxChips : ComboboxInput);
</script>

{#snippet search()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path d="M10.5 4a6.5 6.5 0 1 1 0 13a6.5 6.5 0 1 1 0-13zM15.2 15.2L20 20" />
  </svg>
{/snippet}

<div style="display: flex; justify-content: center; align-items: flex-start; height: 428px">
  <!-- 单选与多选的值形状不同,切换时重建。 -->
  {#key multiple}
    <Combobox {items} {multiple} {hideSelected} {disabled} onCreate={creatable ? create : undefined}>
      <Field
        {variant}
        aria-label="Team"
        placeholder="Search teams…"
        icon={icon ? search : undefined}
        {clearable}
        error={error ? "Choose a team to continue." : undefined}
        style="width: 280px"
      />
      <ComboboxContent>
        <ComboboxList />
        <ComboboxEmpty allSelected="Every team is added">No team found</ComboboxEmpty>
      </ComboboxContent>
    </Combobox>
  {/key}
</div>
