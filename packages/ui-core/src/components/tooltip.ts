/**
 * Tooltip 的框架无关部分。样式在 `styles/tooltip.css`(它引入 `kbd.css`),手感记录在
 * `components/tooltip/craft.md`。
 *
 * 状态:框架只持有 `wanted`(悬停与焦点想要的状态,初值 `false`),由触发器行为的
 * `onOpenChange` 更新,同时转给使用者的 `onOpenChange`;实际状态 `shown = open ?? wanted`,
 * `open` 传了就以它为准。`mounted = shown || held`(`shown` 为真时置 `held`,`onExitComplete` 里清掉)。
 *
 * `TooltipProvider` 与 `TooltipGroup` 不渲染元素:各自建一次
 * `createTooltipProvider(props)` / `createTooltipGroup(props)`,经同一个上下文下传(取最近的一层),
 * 属性变化时写 `scope.options = props`。没有外层时 `scope` 为 `null`。
 *
 * 标记(各框架必须一致),`group = scope?.group === true`:
 *
 * ```
 * Tooltip
 * 唯一的子元素:合上 tooltipTriggerAttrs({ open: shown, id, shortcut }),挂 tooltipTriggerBehavior
 * 仅 mounted 时渲染,portal 到 document.body:
 * <div {...tooltipPositionerAttrs({ group, hoverable })}>          ← tooltipContentBehavior
 *   <div {...tooltipContentAttrs({ id })}>                         role="tooltip"
 *     <div {...tooltipBubbleAttrs()}></div>
 *     <div {...tooltipLabelAttrs({ shortcut })}>
 *       没有快捷键:{content}
 *       有(tooltipShortcutKeys(shortcut) 非空):
 *         <span {...tooltipTextAttrs()}>{content}</span>
 *         <span {...kbdGroupAttrs()} dir="ltr" aria-hidden="true">
 *           逐项:<kbd {...kbdAttrs({ tone: "inverted", text: cap })}>{cap}</kbd>
 *         </span>
 *     </div>
 *     <div {...tooltipPreviousAttrs()}></div>                      永远不渲染子节点,归行为用
 *   </div>
 * </div>
 *
 * 富内容(两行):content = <span {...tooltipRichAttrs()}><span>标题</span><span>说明</span></span>
 * ```
 *
 * - 快捷键必须走 `shortcut`,不要在 `content` 里手写 flex 行。
 * - 图标按钮另写 `aria-label`:触屏不会打开 tooltip,关键信息不能只放在这里。
 * - 禁用的原生按钮不打开;要解释原因就包一层可聚焦元素,用它当触发器。
 * - 触发器同时是下拉触发器时,菜单打开期间传 `open={false}`。
 * - `id` 用框架生成的 id。
 * - 服务端渲染时给 `tooltipTriggerAttrs`、`tooltipLabelAttrs`、`tooltipShortcutKeys` 传同一个 `mac`,
 *   水合后再换成实际平台,两端画出的键帽才一致。
 * - 气泡的主题、圆角、强调色和书写方向由行为照抄触发器所在处,框架不用传;尺寸固定 `default`。
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { animate, forget, frame, reducedMotion, stop, type Values } from "../motion";
import { inheritContext, part } from "../primitives/dom";
import { lastInput, trackModality } from "../primitives/modality";
import * as position from "../primitives/position";
import type { Side } from "../primitives/presence";
import { spring } from "../tokens";
import { ariaKeyShortcuts, isMacPlatform, kbdGroupCaps } from "./kbd";

export type TooltipSide = Side;

export interface TooltipOptions {
  /** 每键一个键帽;键名带空格时传数组。空串等于没有。 */
  shortcut?: string | readonly string[];
  /** 默认 `top`。 */
  side?: TooltipSide;
  /** 默认 8。 */
  sideOffset?: number;
  /** 默认 200,优先于 Provider 与分组。 */
  delayDuration?: number;
  followCursor?: "x" | "y";
  /** 默认 `true`。组内气泡永远不可悬停。 */
  hoverable?: boolean;
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
}

export interface TooltipGroupOptions {
  /** 默认 200。 */
  delayDuration?: number;
  /** 默认 300。 */
  skipDelayDuration?: number;
}

export type TooltipProviderOptions = TooltipGroupOptions;

/** 一组共享时序(分组时还共享气泡)的 tooltip。框架只改 `options`,其余归行为。 */
export interface TooltipScope {
  readonly group: boolean;
  options: TooltipGroupOptions;
  openCount: number;
  closedAt: number;
  /** 组内气泡当前固定的那一侧。 */
  side: TooltipSide | null;
  releaseSide: AbortController | null;
  /** 组内在场(含保持期)的气泡。 */
  shown: TooltipBubble | null;
}

/** 组内交接用。 */
interface TooltipBubble {
  positioner: HTMLElement;
  shape: HTMLElement;
  label: HTMLElement;
  isOpen(): boolean;
  /** 被下一个接手:瞬间消失。 */
  release(): void;
  /** 下一个换了一侧:不保持,直接淡出。 */
  leave(): void;
}

/** 触发器行为与气泡行为之间的联系,按触发器元素查。 */
interface Link {
  /** 最近一次关闭是按下或 Escape:组内也不保持。 */
  instant: boolean;
  /** 指针在触发器上的坐标。 */
  pointer: { x: number; y: number } | null;
  follow: (() => void) | null;
  positioner: HTMLElement | null;
  leaveBubble(to: EventTarget | null): void;
  dismiss(): void;
}

const DELAY = 200;
const SKIP_DELAY = 300;
const GROUP_HOLD = 150;
const SHOWN: Values = { opacity: 1, x: 0, y: 0 };

const links = new WeakMap<Element, Link>();
/** 由悬停或焦点打开的那一个;同一时刻只留一个。 */
let current: Link | null = null;

trackModality();

function createScope(options: TooltipGroupOptions, group: boolean): TooltipScope {
  return { group, options, openCount: 0, closedAt: -Infinity, side: null, releaseSide: null, shown: null };
}

export function createTooltipProvider(options: TooltipProviderOptions = {}): TooltipScope {
  return createScope(options, false);
}

export function createTooltipGroup(options: TooltipGroupOptions = {}): TooltipScope {
  return createScope(options, true);
}

export function tooltipShortcutKeys(shortcut: TooltipOptions["shortcut"], mac = isMacPlatform()): readonly string[] {
  return shortcut ? kbdGroupCaps(shortcut, mac) : [];
}

export function tooltipTriggerAttrs({
  open,
  id,
  shortcut,
  mac,
}: Pick<TooltipOptions, "shortcut"> & { open: boolean; id: string; mac?: boolean }): Attrs {
  const keys = tooltipShortcutKeys(shortcut, mac);
  return {
    "aria-describedby": open ? id : undefined,
    "aria-keyshortcuts": keys.length > 0 ? ariaKeyShortcuts(keys) : undefined,
  };
}

export function tooltipPositionerAttrs({ group, hoverable = true }: { group?: boolean; hoverable?: boolean } = {}): Attrs {
  return {
    class: "zx-tooltip",
    "data-part": "positioner",
    // 字号在 compact 区域里不变。
    "data-zx-size": "default",
    "data-hoverable": flag(hoverable && !group),
  };
}

export function tooltipContentAttrs({ id }: { id: string }): Attrs {
  return { class: "zx-tooltip", "data-part": "content", role: "tooltip", id };
}

export function tooltipBubbleAttrs(): Attrs {
  return { "data-part": "bubble", "aria-hidden": "true" };
}

export function tooltipLabelAttrs({ shortcut, mac }: Pick<TooltipOptions, "shortcut"> & { mac?: boolean } = {}): Attrs {
  return { "data-part": "label", "data-shortcut": flag(tooltipShortcutKeys(shortcut, mac).length > 0) };
}

export function tooltipTextAttrs(): Attrs {
  return { "data-part": "text" };
}

export function tooltipPreviousAttrs(): Attrs {
  return { "data-part": "previous", "aria-hidden": "true" };
}

export function tooltipRichAttrs(): Attrs {
  return { "data-part": "rich" };
}

export interface TooltipTriggerBehaviorOptions {
  /** 实际状态(`open ?? wanted`)。 */
  open: boolean;
  /** 悬停与焦点想要的状态变了。 */
  onOpenChange: (open: boolean) => void;
  delayDuration?: number;
  /** 默认 `true`。 */
  hoverable?: boolean;
  scope?: TooltipScope | null;
}

export function tooltipTriggerBehavior(
  root: HTMLElement,
  initial: TooltipTriggerBehaviorOptions,
): Behavior<TooltipTriggerBehaviorOptions> {
  let options = initial;
  let wanted = false;
  let timer: number | undefined;
  /** 按下之后,指针离开之前不再打开。 */
  let blocked = false;
  let joined: TooltipScope | null = null;
  let escape: AbortController | null = null;
  const events = new AbortController();
  const listen = { signal: events.signal };

  const link: Link = {
    instant: false,
    pointer: null,
    follow: null,
    positioner: null,
    leaveBubble(to) {
      if (!(to instanceof Node && root.contains(to))) set(false);
    },
    dismiss: () => set(false),
  };
  links.set(root, link);

  function cancel(): void {
    clearTimeout(timer);
    timer = undefined;
  }

  function onEscape(event: KeyboardEvent): void {
    if (event.key !== "Escape" || event.defaultPrevented || event.isComposing || !options.open) return;
    // 只关气泡,不连带关掉外面的对话框。
    event.preventDefault();
    set(false, true);
  }

  function commit(next: boolean): void {
    wanted = next;
    if (next) {
      if (current !== link) current?.dismiss();
      current = link;
      joined = options.scope ?? null;
      if (joined) joined.openCount++;
      escape = new AbortController();
      document.addEventListener("keydown", onEscape, { capture: true, signal: escape.signal });
    } else {
      if (current === link) current = null;
      if (joined) {
        joined.openCount--;
        joined.closedAt = performance.now();
        joined = null;
      }
      escape?.abort();
      escape = null;
    }
  }

  function set(next: boolean, instant = false): void {
    cancel();
    if (next === wanted) return;
    link.instant = instant;
    commit(next);
    options.onOpenChange(next);
  }

  function track(event: PointerEvent): void {
    link.pointer = { x: event.clientX, y: event.clientY };
    link.follow?.();
  }

  root.addEventListener(
    "pointerenter",
    (event) => {
      if (event.pointerType === "touch") return;
      track(event);
      if (blocked || wanted || root.matches(":disabled")) return;
      const { scope } = options;
      const warm =
        scope &&
        (scope.openCount > 0 || performance.now() - scope.closedAt < (scope.options.skipDelayDuration ?? SKIP_DELAY));
      const delay = warm ? 0 : (options.delayDuration ?? scope?.options.delayDuration ?? DELAY);
      cancel();
      if (delay <= 0) set(true);
      else timer = window.setTimeout(() => set(true), delay);
    },
    listen,
  );
  root.addEventListener(
    "pointermove",
    (event) => {
      if (event.pointerType !== "touch") track(event);
    },
    listen,
  );
  root.addEventListener(
    "pointerleave",
    (event) => {
      if (event.pointerType === "touch") return;
      blocked = false;
      link.pointer = null;
      cancel();
      const to = event.relatedTarget;
      // 移到气泡(含盖住缝隙的那一条)上不算离开。
      const onto =
        (options.hoverable ?? true) && !options.scope?.group && to instanceof Node && link.positioner?.contains(to);
      if (!onto) set(false);
    },
    listen,
  );
  root.addEventListener(
    "pointerdown",
    (event) => {
      // 触屏没有随后的 `pointerleave`。
      blocked = event.pointerType !== "touch";
      set(false, true);
    },
    listen,
  );
  root.addEventListener(
    "keydown",
    (event) => {
      if (event.key === "Enter" || event.key === " ") set(false, true);
    },
    listen,
  );
  root.addEventListener(
    "focusin",
    (event) => {
      // 指针点击、以及点击后脚本归还的焦点都不打开。
      if (lastInput() !== "keyboard" || !(event.target as Element).matches(":focus-visible")) return;
      if (!root.matches(":disabled")) set(true);
    },
    listen,
  );
  root.addEventListener(
    "focusout",
    (event) => {
      // 组内不算立即关闭:Tab 到邻居时气泡要接着滑过去。
      if (!root.contains(event.relatedTarget as Node | null)) set(false);
    },
    listen,
  );

  return {
    update(next) {
      options = next;
    },
    destroy() {
      events.abort();
      cancel();
      if (wanted) commit(false);
      links.delete(root);
    },
  };
}

export interface TooltipContentBehaviorOptions {
  /** 实际状态(`open ?? wanted`)。 */
  open: boolean;
  anchor: () => HTMLElement | null | undefined;
  side?: TooltipSide;
  sideOffset?: number;
  followCursor?: "x" | "y";
  scope?: TooltipScope | null;
  /** 退场播完、被组内下一个接手或兜底超时:框架此时卸载气泡。 */
  onExitComplete?: () => void;
}

/** 整组固定在一侧,直到页面滚动或窗口尺寸变化。 */
function holdSide(scope: TooltipScope, side: TooltipSide): void {
  scope.side = side;
  if (scope.releaseSide) return;
  const release = new AbortController();
  scope.releaseSide = release;
  const reset = () => {
    scope.side = null;
    scope.releaseSide = null;
    release.abort();
  };
  window.addEventListener("scroll", reset, { capture: true, passive: true, signal: release.signal });
  window.addEventListener("resize", reset, { signal: release.signal });
}

/** `root` 是定位层。 */
export function tooltipContentBehavior(
  root: HTMLElement,
  initial: TooltipContentBehaviorOptions,
): Behavior<TooltipContentBehaviorOptions> {
  let options = initial;
  let started = false;
  let exited = false;
  let released = false;
  let hold: number | undefined;
  let fallback: number | undefined;
  const content = part(root, "content") as HTMLElement;
  const shape = part(content, "bubble") as HTMLElement;
  const label = part(content, "label") as HTMLElement;
  const previous = part(content, "previous") as HTMLElement;
  const events = new AbortController();

  function placement(): position.PositionOptions {
    return {
      anchor: options.anchor,
      side: options.scope?.side ?? options.side ?? "top",
      offset: options.sideOffset ?? 8,
      padding: 5,
    };
  }

  function linkOf(): Link | undefined {
    const anchor = options.anchor();
    return anchor ? links.get(anchor) : undefined;
  }

  /** 跟随指针:逐帧直接写位置,不加缓动。没有指针时停在原处(初次即居中)。 */
  function follow(): void {
    const axis = options.followCursor;
    if (!axis) return;
    const pointer = linkOf()?.pointer;
    const anchor = options.anchor();
    if (!pointer || !anchor) return;
    const rect = anchor.getBoundingClientRect();
    root.style.translate =
      axis === "x"
        ? `${pointer.x - rect.left - rect.width / 2}px 0px`
        : `0px ${pointer.y - rect.top - rect.height / 2}px`;
  }

  function connect(): void {
    const anchor = options.anchor();
    // 定位层自带 `data-zx-size="default"`,不会被触发器处的尺寸覆盖。
    if (options.open && anchor?.isConnected) inheritContext(root, anchor);
    root.style.setProperty("--zx-tooltip-gap", `${options.sideOffset ?? 8}px`);
    if (!options.followCursor) root.style.translate = "";
    const link = linkOf();
    if (!link) return;
    link.positioner = root;
    link.follow = follow;
    follow();
  }

  function mark(open: boolean): void {
    const state = open ? "open" : "closed";
    root.setAttribute("data-state", state);
    content.setAttribute("data-state", state);
    content.inert = !open;
  }

  /** 退场终点与进场起点:朝触发器方向偏 4px。 */
  function hidden(): Values {
    if (reducedMotion()) return { opacity: 0 };
    switch (root.getAttribute("data-side")) {
      case "bottom":
        return { opacity: 0, x: 0, y: -4 };
      case "left":
        return { opacity: 0, x: 4, y: 0 };
      case "right":
        return { opacity: 0, x: -4, y: 0 };
      default:
        return { opacity: 0, x: 0, y: 4 };
    }
  }

  function settleShape(): void {
    forget(shape, "width", "height");
    shape.style.width = "";
    shape.style.height = "";
  }

  function enter(): void {
    if (released) animate(content, hidden(), "instant");
    released = false;
    animate(label, { x: 0, y: 0, opacity: 1 }, "fast");
    animate(content, SHOWN, "fast");
  }

  /** 从旧气泡此刻画出的矩形滑到自己的,文字跟着中心走并交叉淡化。 */
  function glide(from: TooltipBubble): void {
    const a = from.shape.getBoundingClientRect();
    const ghost = from.label.cloneNode(true) as HTMLElement;
    from.release();
    animate(content, SHOWN, "instant");
    const b = shape.getBoundingClientRect();
    // 客户端矩形是屏幕像素,祖先有缩放时要除回去。
    const scale = b.width / shape.offsetWidth || 1;
    const dx = (a.left + a.right - b.left - b.right) / 2 / scale;
    const dy = (a.top + a.bottom - b.top - b.bottom) / 2 / scale;
    animate(
      shape,
      { x: (a.left - b.left) / scale, y: (a.top - b.top) / scale, width: a.width / scale, height: a.height / scale },
      "instant",
    );
    // 到位后交还给 CSS 的 100%,之后内容变化时底块跟着走。
    animate(shape, { x: 0, y: 0, width: b.width / scale, height: b.height / scale }, "fast", {
      onComplete: settleShape,
    });
    animate(label, { x: dx, y: dy, opacity: 0 }, "instant");
    animate(label, { x: 0, y: 0, opacity: 1 }, "fast");
    ghost.removeAttribute("style");
    for (const element of ghost.querySelectorAll("[id]")) element.removeAttribute("id");
    previous.replaceChildren(ghost);
    animate(previous, { x: dx, y: dy, opacity: 1 }, "instant");
    animate(previous, { x: 0, y: 0 }, "fast");
    animate(previous, { opacity: 0 }, { exit: "fast" }, { onComplete: () => previous.replaceChildren() });
  }

  function finish(): void {
    if (options.open || exited) return;
    exited = true;
    clearTimeout(hold);
    clearTimeout(fallback);
    options.onExitComplete?.();
  }

  function exit(): void {
    const { scope } = options;
    if (scope?.shown === bubble) scope.shown = null;
    mark(false);
    animate(content, hidden(), { exit: "fast" }, { onComplete: finish });
  }

  const bubble: TooltipBubble = {
    positioner: root,
    shape,
    label,
    isOpen: () => options.open,
    release() {
      clearTimeout(hold);
      stop(shape);
      settleShape();
      animate(content, { opacity: 0 }, "instant");
      released = true;
      mark(false);
      finish();
    },
    leave() {
      clearTimeout(hold);
      exit();
    },
  };

  function show(): void {
    clearTimeout(hold);
    clearTimeout(fallback);
    exited = false;
    mark(true);
    const { scope } = options;
    if (!scope?.group) return enter();
    const from = scope.shown;
    // 保持期内回到同一个触发器。
    if (from === bubble) return enter();
    const side = root.getAttribute("data-side") as TooltipSide;
    scope.shown = bubble;
    holdSide(scope, side);
    if (!from || from.isOpen() || !from.positioner.isConnected) return enter();
    if (from.positioner.getAttribute("data-side") === side) return glide(from);
    // 翻到了另一侧:滑过去会跨过按钮,旧的淡出、新的进场。
    from.leave();
    enter();
  }

  function hide(): void {
    clearTimeout(hold);
    clearTimeout(fallback);
    const { scope } = options;
    const held = scope?.group === true && scope.shown === bubble && !linkOf()?.instant;
    if (held) hold = window.setTimeout(exit, GROUP_HOLD);
    else exit();
    // 后台标签页里动画回调可能停摆。
    fallback = window.setTimeout(finish, spring.fast.exit * 1000 + 100 + (scope?.group ? GROUP_HOLD : 0));
  }

  animate(content, { opacity: 0 }, "instant");
  mark(options.open);
  const placed = position.behavior(root, placement());
  connect();
  root.addEventListener(
    "pointerleave",
    (event) => {
      if (event.pointerType !== "touch") linkOf()?.leaveBubble(event.relatedTarget);
    },
    { signal: events.signal },
  );
  // 晚一帧起步:实际所在侧(翻转后)这时才写到 `data-side` 上,组内接手也要等定位算好。
  const cancelStart = frame(() => {
    started = true;
    placed.update(placement());
    connect();
    if (!options.open) return finish();
    animate(content, hidden(), "instant");
    show();
  });

  return {
    update(next) {
      const was = options.open;
      options = next;
      // 退场中的气泡留在原处。
      if (next.open) placed.update(placement());
      connect();
      if (!started || next.open === was) return;
      if (next.open) show();
      else hide();
    },
    destroy() {
      cancelStart();
      clearTimeout(hold);
      clearTimeout(fallback);
      events.abort();
      if (options.scope?.shown === bubble) options.scope.shown = null;
      const link = linkOf();
      if (link?.positioner === root) {
        link.positioner = null;
        link.follow = null;
      }
      placed.destroy();
      for (const element of [content, shape, label, previous]) stop(element);
    },
  };
}
