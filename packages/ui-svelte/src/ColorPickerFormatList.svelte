<script lang="ts">
  import type { ColorFormat } from "@zerx-ui/core/color-picker";
  import "@zerx-ui/core/styles/dropdown.css";
  import { untrack } from "svelte";
  import { menuOwnerContext } from "./context";
  import MenuItem from "./MenuItem.svelte";
  import MenuPopup from "./MenuPopup.svelte";

  let {
    format,
    onSelect,
    stealth: initialStealth,
  }: { format: ColorFormat; onSelect: (format: ColorFormat) => void; stealth: boolean } = $props();

  const owner = menuOwnerContext.require("ColorPicker");
  const formats: ColorFormat[] = ["hex", "rgb", "hsl", "oklch"];
  // 随页面打开时不抢焦点,直到使用者自己进入菜单。
  let stealth = $state(untrack(() => initialStealth));
  $effect.pre(() => {
    if (!owner.open) stealth = false;
  });
</script>

<MenuPopup
  class="zx-color-format-menu"
  id={owner.id}
  size={owner.size}
  options={{
    menu: owner.menu,
    open: owner.open,
    onOpenChange: owner.setOpen,
    focus: stealth ? "none" : "rows",
    shield: !stealth,
  }}
  onpointerdown={() => (stealth = false)}
>
  {#each formats as each (each)}
    <MenuItem value={each} label={each.toUpperCase()} checked={each === format} onSelect={() => onSelect(each)} />
  {/each}
</MenuPopup>
