<script lang="ts">
  import { dialogFooterAttrs } from "@zerx-ui/core/dialog";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/dialog.css";
  import type { DialogFooterProps } from "./dialog";

  let { children, class: className, ref = $bindable(), ...rest }: DialogFooterProps = $props();

  const attrs = dialogFooterAttrs();
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>{@render children?.()}</div>
