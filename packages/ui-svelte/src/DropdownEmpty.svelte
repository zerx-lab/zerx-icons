<script lang="ts">
  import { dropdownEmptyAttrs } from "@zerx-ui/core/dropdown";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/dropdown.css";
  import type { DropdownEmptyProps } from "./dropdown";

  let { children, class: className, ref = $bindable(), ...rest }: DropdownEmptyProps = $props();
</script>

<div bind:this={ref} {...rest} {...dropdownEmptyAttrs()} class={className}>{@render children?.()}</div>
