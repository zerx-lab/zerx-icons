<script lang="ts">
  import { SidebarProvider, type SidebarProviderProps } from "@zerx-ui/svelte";

  /** 预览框:高度固定,永远按桌面布局,不写 cookie,也就不会贴到页面上。 */
  let { height = 560, style, children, ...props }: SidebarProviderProps & { height?: number } = $props();
</script>

<SidebarProvider
  mobileBreakpoint={0}
  persist={false}
  style={`--sidebar-height:${height}px;height:${height}px;overflow:hidden;${style ?? ""}`}
  {...props}
>
  {@render children?.()}
</SidebarProvider>
