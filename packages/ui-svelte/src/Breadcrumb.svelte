<script lang="ts">
  import { breadcrumbAttrs, breadcrumbBehavior } from "@zerx-ui/core/breadcrumb";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/breadcrumb.css";
  import { behavior } from "./adapter.svelte";
  import type { BreadcrumbProps } from "./breadcrumb";
  import { breadcrumbContext } from "./context";

  let { label, size, separator, class: className, children, ref = $bindable(), ...rest }: BreadcrumbProps = $props();

  breadcrumbContext.set({
    get separator() {
      return separator;
    },
  });

  const root = behavior(breadcrumbBehavior, () => undefined);
  const attrs = $derived(
    breadcrumbAttrs({
      label,
      size,
      separator: separator === undefined ? "chevron" : separator === null ? "none" : "custom",
    }),
  );
</script>

<nav bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach root}>
  <div data-part="highlight" aria-hidden="true"></div>
  {@render children?.()}
</nav>
