<script lang="ts">
  import { dialogHeaderAttrs } from "@zerx-ui/core/dialog";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/dialog.css";
  import type { DialogHeaderProps } from "./dialog";

  let { children, class: className, ref = $bindable(), ...rest }: DialogHeaderProps = $props();

  const attrs = dialogHeaderAttrs();
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>{@render children?.()}</div>
