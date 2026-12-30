<script lang="ts">
  import { menuItemBehavior, menuOptionAttrs } from "@zerx-ui/core/menu";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/select.css";
  import { untrack } from "svelte";
  import { behavior } from "./adapter.svelte";
  import { selectCollectContext, selectContext } from "./context";
  import MenuCheck from "./MenuCheck.svelte";
  import type { SelectItemProps } from "./select";

  let { value, label, icon, disabled, ref = $bindable(), ...rest }: SelectItemProps = $props();

  const select = selectContext.require("SelectItem");
  const collecting = selectCollectContext.get();
  /** 收集模式下标记自己的位置。 */
  let marker = $state<HTMLElement>();
  if (collecting) {
    $effect(() =>
      untrack(() =>
        select.register({
          get value() {
            return value;
          },
          get label() {
            return label;
          },
          get icon() {
            return icon;
          },
          get disabled() {
            return disabled;
          },
          node: marker!,
        }),
      ),
    );
  }
  const item = behavior(menuItemBehavior, () => ({ onSelect: () => select.setValue(value) }));
  const attrs = $derived(menuOptionAttrs({ value, label, disabled, selected: select.value === value }));
</script>

{#if collecting}
  <i bind:this={marker}></i>
{:else}
  <div bind:this={ref} {...rest} {...attrs} {@attach item}>
    {#if icon}<span data-part="icon" aria-hidden="true">{@render icon()}</span>{/if}
    <span data-part="text">{label}</span>
    <MenuCheck />
  </div>
{/if}
