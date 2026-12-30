<script lang="ts">
  import { dropdownSearchAttrs, dropdownSearchBehavior, dropdownSearchInputAttrs } from "@zerx-ui/core/dropdown";
  import { search } from "@zerx-ui/core/glyphs";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/dropdown.css";
  import { behavior, controllable } from "./adapter.svelte";
  import { menuPanelContext } from "./context";
  import type { DropdownSearchProps } from "./dropdown";
  import Icon from "./Icon.svelte";

  let {
    value = $bindable(),
    defaultValue = "",
    onValueChange,
    placeholder = "Search…",
    autoFocus = true,
    clearOnClose = true,
    class: className,
    ref = $bindable(),
    ...rest
  }: DropdownSearchProps = $props();

  const panel = menuPanelContext.require("DropdownSearch");
  const query = controllable(
    () => value,
    (next) => {
      value = next;
    },
    () => defaultValue,
    (next) => onValueChange?.(next),
  );
  const setQuery = (next: string) => {
    query.current = next;
  };
  const band = behavior(dropdownSearchBehavior, () => ({
    open: panel.open,
    value: query.current,
    clearOnClose,
    onValueChange: setQuery,
  }));
</script>

<div bind:this={ref} {...rest} {...dropdownSearchAttrs()} class={className} {@attach band}>
  <Icon glyph={search} />
  <input
    type="text"
    {...dropdownSearchInputAttrs({ placeholder, autoFocus })}
    value={query.current}
    {placeholder}
    oninput={(event) => setQuery(event.currentTarget.value)}
    autocomplete="off"
    autocorrect="off"
    autocapitalize="off"
    spellcheck="false"
  />
</div>
