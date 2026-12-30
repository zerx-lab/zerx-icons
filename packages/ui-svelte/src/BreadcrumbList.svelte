<script lang="ts">
  import { breadcrumbListAttrs, breadcrumbListBehavior } from "@zerx-ui/core/breadcrumb";
  import { flushSync } from "svelte";
  import { behavior } from "./adapter.svelte";
  import type { BreadcrumbListProps } from "./breadcrumb";

  let { count, onHiddenChange, children, ref = $bindable(), ...rest }: BreadcrumbListProps = $props();

  const list = behavior(breadcrumbListBehavior, () => ({
    count,
    onHiddenChange: (hidden: number, resized: boolean) => {
      onHiddenChange?.(hidden);
      // 尺寸或内容变化引起的折叠要在这一帧绘制前应用。
      if (resized) flushSync();
    },
  }));
</script>

<!-- `Attrs` 的 `type` 是按钮的取值,与 `<ol>` 的不兼容;这里没有写它。 -->
<ol bind:this={ref} {...rest} {...breadcrumbListAttrs() as Record<string, string>} {@attach list}>
  {@render children?.()}
</ol>
