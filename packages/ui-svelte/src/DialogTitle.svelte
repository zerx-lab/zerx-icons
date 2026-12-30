<script lang="ts">
  import { dialogTitleAttrs } from "@zerx-ui/core/dialog";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/dialog.css";
  import { dialogContext } from "./context";
  import type { DialogTitleProps } from "./dialog";

  let { children, class: className, ref = $bindable(), ...rest }: DialogTitleProps = $props();

  const attrs = dialogTitleAttrs({ ids: dialogContext.require("DialogTitle").ids });
</script>

<h2 bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>{@render children?.()}</h2>
