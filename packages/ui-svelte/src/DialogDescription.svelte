<script lang="ts">
  import { dialogDescriptionAttrs } from "@zerx-ui/core/dialog";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/dialog.css";
  import { dialogContext } from "./context";
  import type { DialogDescriptionProps } from "./dialog";

  let { children, class: className, ref = $bindable(), ...rest }: DialogDescriptionProps = $props();

  const attrs = dialogDescriptionAttrs({ ids: dialogContext.require("DialogDescription").ids });
</script>

<p bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>{@render children?.()}</p>
