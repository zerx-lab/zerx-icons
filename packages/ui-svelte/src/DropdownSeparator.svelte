<script lang="ts">
  import { dropdownSeparatorAttrs } from "@zerx-ui/core/dropdown";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/dropdown.css";
  import type { DropdownSeparatorProps } from "./dropdown";

  let { class: className, ref = $bindable(), ...rest }: DropdownSeparatorProps = $props();
</script>

<div bind:this={ref} {...rest} {...dropdownSeparatorAttrs()} class={className}></div>
