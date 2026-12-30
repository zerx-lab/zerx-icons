<script lang="ts">
  import type { HTMLAnchorAttributes } from "svelte/elements";

  // 代替路由库的链接组件:收下原生属性即可。
  let { to, children, ...rest }: HTMLAnchorAttributes & { to: string } = $props();
</script>

<a {...rest} href={`#${to}`}>{@render children?.()}</a>
