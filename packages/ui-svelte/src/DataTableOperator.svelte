<!-- 筛选条件里点开换运算符的那个词。 -->
<script lang="ts">
  import { mergeProps } from "./adapter.svelte";
  import { capital } from "./data-table-helpers";
  import DropdownContent from "./DropdownContent.svelte";
  import DropdownMenu from "./DropdownMenu.svelte";
  import DropdownTrigger from "./DropdownTrigger.svelte";
  import MenuItem from "./MenuItem.svelte";

  let { value, choices, onChange }: { value: string; choices: readonly string[]; onChange: (op: string) => void } =
    $props();
</script>

<DropdownMenu>
  <DropdownTrigger>
    {#snippet child(props)}
      <button {...mergeProps(props, { type: "button", "data-part": "word" })}>{value}</button>
    {/snippet}
  </DropdownTrigger>
  <DropdownContent width={144} align="start">
    {#each choices as choice (choice)}
      <MenuItem value={choice} label={capital(choice)} checked={choice === value} onSelect={() => onChange(choice)} />
    {/each}
  </DropdownContent>
</DropdownMenu>
