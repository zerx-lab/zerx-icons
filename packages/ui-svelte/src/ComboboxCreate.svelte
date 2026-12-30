<!-- 「新建」行,只由 `ComboboxList` 渲染。 -->
<script lang="ts">
  import { plus } from "@zerx-ui/core/glyphs";
  import { menuItemBehavior, menuOptionAttrs } from "@zerx-ui/core/menu";
  import { behavior } from "./adapter.svelte";
  import { comboboxContext } from "./context";
  import Icon from "./Icon.svelte";

  /** 新建行的值:私有区字符开头,不与使用者的值冲突。 */
  const CREATE = "\uE000create";

  let { query }: { query: string } = $props();

  const combobox = comboboxContext.require("ComboboxList");
  const uid = $props.id();
  const itemId = `zx-${uid}`;
  const label = $derived(combobox.createLabel(query));
  const item = behavior(menuItemBehavior, () => ({
    onSelect: () => {
      const created = combobox.onCreate?.(query);
      if (created && !combobox.selected.includes(created.value)) {
        combobox.setSelected(combobox.multiple ? [...combobox.selected, created.value] : [created.value]);
      }
      combobox.setOpen(false);
      combobox.setDraft(null);
      combobox.setQuery("");
    },
  }));
</script>

<div {...menuOptionAttrs({ id: itemId, value: CREATE, label, keepOpen: true })} {@attach item}>
  <span data-part="icon" aria-hidden="true"><Icon glyph={plus} /></span>
  <span data-part="text">{label}</span>
</div>
