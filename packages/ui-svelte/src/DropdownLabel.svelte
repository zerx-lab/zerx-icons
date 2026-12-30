<script lang="ts">
  import { dropdownLabelAttrs } from "@zerx-ui/core/dropdown";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/dropdown.css";
  import type { DropdownLabelProps } from "./dropdown";

  let { children, class: className, ref = $bindable(), ...rest }: DropdownLabelProps = $props();
</script>

<div bind:this={ref} {...rest} {...dropdownLabelAttrs()} class={className}>{@render children?.()}</div>
