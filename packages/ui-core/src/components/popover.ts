/**
 * DatePicker 与 ColorPickerPopover 共用的非模态弹层:定位、进退场、层栈、透明遮挡层。
 * 样式在 `styles/popover.css`。
 *
 * ```
 * <div {...popoverShieldAttrs()} />                     [shield] 紧挨在定位层前面
 * <div {...popoverPositionerAttrs()}>                   ← popoverBehavior(这个元素)
 *   <div {...popoverPanelAttrs(...)}>                   进退场在这一层
 * ```
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { inheritContext } from "../primitives/dom";
import * as layer from "../primitives/layer";
import * as position from "../primitives/position";
import * as presence from "../primitives/presence";

export interface PopoverOptions {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onExitComplete?: (() => void) | undefined;
  /** 定位参照,也是遮挡层上挖开的洞。 */
  anchor: () => Element | null | undefined;
  /** 遮挡层挖空的元素,默认是 `anchor`。 */
  hole?: (() => Element | null | undefined) | undefined;
  /** 点它们与聚焦它们都不算到了弹层外面。 */
  inside?: (() => (Element | null | undefined)[]) | undefined;
  /** 打开后聚焦谁;不给则不动焦点。 */
  initialFocus?: (() => HTMLElement | null | undefined) | undefined;
  /** 关闭后焦点回到谁;`false` 不归还。 */
  returnFocus?: (() => HTMLElement | null | undefined) | false | undefined;
}

export function popoverShieldAttrs(): Attrs {
  return { class: "zx-popover-shield", "aria-hidden": "true" };
}

export function popoverPositionerAttrs(): Attrs {
  return { class: "zx-popover-positioner" };
}

export interface PopoverPanelAttrsOptions {
  class: string;
  id?: string | undefined;
  /** 所在表面的层级,页面是 1;面板高 2 级,最高 8。 */
  substrate?: number | undefined;
  size?: "default" | "compact" | undefined;
  "aria-label"?: string | undefined;
  stacked?: boolean | undefined;
}

export function popoverPanelAttrs({ substrate = 1, size, stacked, ...options }: PopoverPanelAttrsOptions): Attrs {
  return {
    class: `zx-popover ${options.class}`,
    ...(options.id !== undefined && { id: options.id }),
    role: "dialog",
    "aria-label": options["aria-label"],
    "data-surface": String(Math.min(substrate + 2, 8)),
    "data-zx-size": size,
    "data-stacked": flag(stacked),
  };
}

function scrollableUnder(x: number, y: number, skip: Element, dy: number): Element | null {
  for (let node = document.elementsFromPoint(x, y).find((each) => each !== skip) ?? null; node; node = node.parentElement) {
    if (node.scrollHeight > node.clientHeight && /auto|scroll/.test(getComputedStyle(node).overflowY)) {
      if (dy < 0 ? node.scrollTop > 0 : node.scrollTop + node.clientHeight < node.scrollHeight - 1) return node;
    }
  }
  return null;
}

export function popoverBehavior(positioner: HTMLElement, initial: PopoverOptions): Behavior<PopoverOptions> {
  let options = initial;
  let open = false;
  let layering: layer.LayerHandle | null = null;
  const panel = positioner.firstElementChild as HTMLElement;
  const before = positioner.previousElementSibling;
  const shield = before instanceof HTMLElement && before.classList.contains("zx-popover-shield") ? before : null;
  const events = new AbortController();
  const listen = { signal: events.signal };

  const source = options.anchor();
  if (source) inheritContext(positioner, source);
  const placeOptions: position.PositionOptions = {
    anchor: () => options.anchor(),
    side: "bottom",
    align: "start",
    offset: 6,
    padding: 8,
    onPlace: () => cutShield(),
  };
  const placing = position.behavior(positioner, placeOptions);
  const presenceOptions = (): presence.PresenceOptions => ({
    open: options.open,
    kind: "popup",
    onExitComplete: () => options.onExitComplete?.(),
  });
  const presenting = presence.behavior(panel, presenceOptions());

  /** 锚点处挖空:再按锚点字段落在它自己身上。 */
  function cutShield(): void {
    const rect = (options.hole ?? options.anchor)()?.getBoundingClientRect();
    if (!shield || !rect) return;
    const { left, top, right, bottom } = rect;
    shield.style.clipPath = `polygon(evenodd, 0 0, 100% 0, 100% 100%, 0 100%, 0 0, ${left}px ${top}px, ${left}px ${bottom}px, ${right}px ${bottom}px, ${right}px ${top}px, ${left}px ${top}px)`;
  }

  const layerOptions = (): layer.LayerOptions => ({
    onDismiss: () => options.onOpenChange(false),
    inside: () => [options.anchor(), ...(options.inside?.() ?? [])],
    backdrop: () => shield,
    initialFocus: options.initialFocus ?? false,
    returnFocus: options.returnFocus ?? false,
  });

  function sync(): void {
    if (options.open === open) {
      layering?.update(layerOptions());
      return;
    }
    open = options.open;
    shield?.toggleAttribute("data-active", open);
    if (open) {
      layering = layer.behavior(positioner, layerOptions());
      cutShield();
    } else {
      layering?.update(layerOptions());
      layering?.destroy();
      layering = null;
    }
  }

  // 焦点移到弹层和锚点之外就关闭;上面还叠着别的层(菜单)时归它管。
  document.addEventListener(
    "focusin",
    (event) => {
      const target = event.target as Node;
      if (!open || !layering?.isTop() || positioner.contains(target)) return;
      for (const element of [options.anchor(), ...(options.inside?.() ?? [])]) if (element?.contains(target)) return;
      options.onOpenChange(false);
    },
    listen,
  );
  shield?.addEventListener("contextmenu", (event) => event.preventDefault(), listen);
  // 按在遮挡层上会关闭弹层并归还焦点,浏览器随后的默认处理会再把焦点清掉。
  shield?.addEventListener("mousedown", (event) => event.preventDefault(), listen);
  // 遮挡层盖住了页面里的滚动容器,把滚轮交给指针下的那一个;整页滚动照常穿过。
  shield?.addEventListener(
    "wheel",
    (event) => scrollableUnder(event.clientX, event.clientY, shield, event.deltaY)?.scrollBy(event.deltaX, event.deltaY),
    { signal: events.signal, passive: true },
  );
  window.addEventListener("scroll", () => open && cutShield(), { signal: events.signal, capture: true, passive: true });
  sync();

  return {
    update(next) {
      options = next;
      placing.update(placeOptions);
      presenting.update(presenceOptions());
      sync();
    },
    destroy() {
      events.abort();
      layering?.destroy();
      placing.destroy();
      presenting.destroy();
    },
  };
}
