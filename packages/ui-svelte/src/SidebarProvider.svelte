<script lang="ts">
  import {
    SIDEBAR_BREAKPOINT,
    SIDEBAR_WIDTH,
    SIDEBAR_WIDTH_MOBILE,
    sidebarPart,
    sidebarProviderBehavior,
    sidebarProviderVars,
    sidebarShortcut,
    writeSidebarCookie,
    type SidebarSide,
  } from "@zerx-ui/core/sidebar";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/sidebar.css";
  import { behavior, controllable } from "./adapter.svelte";
  import { sidebarContext } from "./context";
  import type { SidebarProviderProps } from "./sidebar";

  let {
    open = $bindable(),
    defaultOpen = true,
    onOpenChange,
    persist = true,
    peek = "none",
    shortcut: shortcutProp,
    mobileBreakpoint = SIDEBAR_BREAKPOINT,
    width: widthProp = SIDEBAR_WIDTH,
    widthMobile = SIDEBAR_WIDTH_MOBILE,
    class: className,
    style,
    children,
    ref = $bindable(),
    ...rest
  }: SidebarProviderProps = $props();

  const desktop = controllable(
    () => open,
    (next) => {
      open = next;
    },
    () => defaultOpen,
    (next) => {
      if (persist) writeSidebarCookie(next);
      onOpenChange?.(next);
    },
  );
  let openMobile = $state(false);
  let isMobile = $state(false);
  let peeking = $state(false);
  let dragging = $state(false);
  let side = $state<SidebarSide>("left");
  // 拖出来的宽度盖过 `width`,直到 `width` 变了。
  let dragged = $state.raw<{ base: string; width: string } | null>(null);
  const width = $derived(dragged?.base === widthProp ? dragged.width : widthProp);
  const isPeeking = $derived(peeking && !desktop.current && !isMobile && peek !== "none");
  const shortcut = $derived(sidebarShortcut(side, shortcutProp));

  function setOpen(next: boolean | ((previous: boolean) => boolean)): void {
    desktop.current = typeof next === "function" ? next(desktop.current) : next;
  }

  function setOpenMobile(next: boolean | ((previous: boolean) => boolean)): void {
    openMobile = typeof next === "function" ? next(openMobile) : next;
  }

  function toggleSidebar(): void {
    if (isMobile) openMobile = !openMobile;
    else desktop.current = !desktop.current;
  }

  sidebarContext.set({
    get state() {
      return desktop.current ? "expanded" : "collapsed";
    },
    get open() {
      return desktop.current;
    },
    setOpen,
    get openMobile() {
      return openMobile;
    },
    setOpenMobile,
    get isMobile() {
      return isMobile;
    },
    toggleSidebar,
    get isPeeking() {
      return isPeeking;
    },
    get width() {
      return width;
    },
    get side() {
      return side;
    },
    get shortcut() {
      return shortcut;
    },
    get peek() {
      return peek;
    },
    get widthMobile() {
      return widthMobile;
    },
    get dragging() {
      return dragging;
    },
    setDragging(next) {
      dragging = next;
    },
    resize(next) {
      dragged = { base: widthProp, width: `${next}px` };
    },
    setSide(next) {
      side = next;
    },
    get root() {
      return ref ?? null;
    },
  });

  const provider = behavior(sidebarProviderBehavior, () => ({
    open: desktop.current,
    shortcut,
    peek,
    peeking: isPeeking,
    dragging,
    breakpoint: mobileBreakpoint,
    onToggle: toggleSidebar,
    onPeekingChange: (next: boolean) => {
      peeking = next;
    },
    onMobileChange: (next: boolean) => {
      isMobile = next;
    },
  }));
  const attrs = sidebarPart("provider");
  const vars = $derived(
    Object.entries(sidebarProviderVars(width, widthMobile))
      .map(([name, value]) => `${name}:${value}`)
      .join(";"),
  );
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} style={`${vars};${style ?? ""}`} {@attach provider}>
  {@render children?.()}
</div>
