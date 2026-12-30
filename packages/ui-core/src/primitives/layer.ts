/**
 * 可关闭层的栈。每个打开着的弹层对它的根元素建一个,关闭(`open` 变假)时立刻 `destroy`,
 * 不等退场播完。Escape 与点外部只作用于最上层;`modal` 层另外困住焦点、让背景 `inert`、锁滚动。
 */
import type { Behavior } from "../behavior";
import { frame } from "../motion";
import { lastInput, trackModality } from "./modality";

export type DismissReason = "escape" | "outside";

export interface LayerOptions {
  onDismiss: (reason: DismissReason) => void;
  /** 模态:困住焦点、背景 `inert`、锁滚动,默认 `false`。 */
  modal?: boolean;
  /** 默认 `true`。为 `false` 时 Escape 也不会落到下面的层。 */
  dismissOnEscape?: boolean;
  /** 默认 `true`。 */
  dismissOnOutsidePress?: boolean;
  /** 点它们不算点外部(触发按钮等)。 */
  inside?: () => (Element | null | undefined)[];
  /** 遮罩:保持可点(点它算点外部),不设 `inert`。 */
  backdrop?: () => Element | null | undefined;
  /**
   * 打开后聚焦谁。`false` 不动焦点。默认:`modal` 时依次找 `[data-autofocus]`、
   * 第一个可聚焦元素、根元素;非模态不动。
   */
  initialFocus?: (() => HTMLElement | null | undefined) | false;
  /** 关闭后焦点回到谁。默认是打开前聚焦的元素;`false` 不归还。 */
  returnFocus?: (() => HTMLElement | null | undefined) | false;
}

export interface LayerHandle extends Behavior<LayerOptions> {
  /** 是否是最上层。 */
  isTop(): boolean;
}

interface Layer {
  root: HTMLElement;
  options: LayerOptions;
}

const stack: Layer[] = [];
let listeners: AbortController | null = null;
const inerted = new Set<Element>();
let unlock: (() => void) | null = null;
/** 触摸时等 `click` 再关,免得一滑动页面就关掉弹层。 */
let touchOutside: Layer | null = null;

const tabbable =
  "a[href], area[href], button, input, select, textarea, summary, iframe, audio[controls], video[controls], [tabindex], [contenteditable]:not([contenteditable=false])";

function contains(layer: Layer, target: Node): boolean {
  if (layer.root.contains(target)) return true;
  for (const element of layer.options.inside?.() ?? []) {
    if (element?.contains(target)) return true;
  }
  // 可悬停的 tooltip 盖在弹层上,但不进层栈:点它不算点外部。
  return target instanceof Element && target.closest('.zx-tooltip[data-part="positioner"]') !== null;
}

function topModalIndex(): number {
  for (let i = stack.length - 1; i >= 0; i--) {
    if (stack[i]?.options.modal) return i;
  }
  return -1;
}

/** 最上面的模态层及其之上各层可聚焦的元素,按层再按文档顺序。 */
function focusables(from: number): HTMLElement[] {
  const found: HTMLElement[] = [];
  for (let i = from; i < stack.length; i++) {
    const layer = stack[i] as Layer;
    for (const element of layer.root.querySelectorAll<HTMLElement>(tabbable)) {
      if (
        element.tabIndex >= 0 &&
        !element.hasAttribute("disabled") &&
        !element.closest("[inert]") &&
        element.checkVisibility({ visibilityProperty: true })
      ) {
        found.push(element);
      }
    }
  }
  return found;
}

/** 只把最上面模态层"之外"的兄弟节点设为 `inert`;别人设的不动。 */
function updateInert(): void {
  const next = new Set<Element>();
  const modal = topModalIndex();
  if (modal >= 0) {
    const keep: Element[] = [];
    for (let i = modal; i < stack.length; i++) {
      const { root, options } = stack[i] as Layer;
      keep.push(root);
      const backdrop = options.backdrop?.();
      if (backdrop) keep.push(backdrop);
      if (i > modal) {
        for (const element of options.inside?.() ?? []) if (element) keep.push(element);
      }
    }
    // 保留元素的整条祖先链;链上每一层的其他子节点设 `inert`。
    const path = new Set<Element>();
    for (const element of keep) {
      for (let node: Element | null = element; node && node !== document.body; node = node.parentElement) {
        path.add(node);
      }
    }
    for (const node of path) {
      for (const sibling of node.parentElement?.children ?? []) {
        if (path.has(sibling) || sibling.tagName === "SCRIPT" || sibling.tagName === "STYLE") continue;
        if (keep.some((element) => element.contains(sibling))) continue;
        if (inerted.has(sibling) || !sibling.hasAttribute("inert")) next.add(sibling);
      }
    }
  }
  for (const element of inerted) {
    if (next.has(element)) continue;
    element.removeAttribute("inert");
    inerted.delete(element);
  }
  for (const element of next) {
    element.setAttribute("inert", "");
    inerted.add(element);
  }
}

/** 锁住页面滚动,滚动条的位置保留,页面不横向移动。 */
function lockScroll(): () => void {
  const html = document.documentElement;
  const { body } = document;
  const scrollbar = window.innerWidth - html.clientWidth;
  const previous = [html.style.overflow, html.style.scrollbarGutter, html.style.overscrollBehavior, body.style.paddingRight];
  html.style.overflow = "hidden";
  html.style.overscrollBehavior = "contain";
  if (scrollbar > 0) {
    if (CSS.supports("scrollbar-gutter", "stable")) html.style.scrollbarGutter = "stable";
    else body.style.paddingRight = `${parseFloat(getComputedStyle(body).paddingRight) + scrollbar}px`;
  }
  return () => {
    [html.style.overflow, html.style.scrollbarGutter, html.style.overscrollBehavior, body.style.paddingRight] =
      previous as [string, string, string, string];
  };
}

function update(): void {
  updateInert();
  const locked = stack.some((layer) => layer.options.modal);
  if (locked && !unlock) unlock = lockScroll();
  else if (!locked && unlock) {
    unlock();
    unlock = null;
  }
}

function dismissOutside(layer: Layer): void {
  if (layer.options.dismissOnOutsidePress !== false) layer.options.onDismiss("outside");
}

function listen(): void {
  if (listeners) return;
  listeners = new AbortController();
  const { signal } = listeners;
  document.addEventListener(
    "keydown",
    (event) => {
      const top = stack[stack.length - 1];
      if (!top || event.key !== "Escape" || event.defaultPrevented || event.isComposing) return;
      event.preventDefault();
      if (top.options.dismissOnEscape !== false) top.options.onDismiss("escape");
    },
    { signal },
  );
  // 焦点困在模态层里:Tab 到头绕回来。
  document.addEventListener(
    "keydown",
    (event) => {
      const modal = topModalIndex();
      if (event.key !== "Tab" || modal < 0 || event.defaultPrevented) return;
      const elements = focusables(modal);
      const index = elements.indexOf(document.activeElement as HTMLElement);
      const next = event.shiftKey ? (index <= 0 ? elements.length - 1 : index - 1) : (index + 1) % elements.length;
      event.preventDefault();
      (elements[next] ?? stack[modal]?.root)?.focus();
    },
    { signal },
  );
  document.addEventListener(
    "pointerdown",
    (event) => {
      touchOutside = null;
      const top = stack[stack.length - 1];
      if (!top || contains(top, event.target as Node)) return;
      if (event.pointerType === "touch") touchOutside = top;
      else dismissOutside(top);
    },
    { signal, capture: true },
  );
  document.addEventListener(
    "click",
    (event) => {
      const pressed = touchOutside;
      touchOutside = null;
      if (pressed && stack[stack.length - 1] === pressed && !contains(pressed, event.target as Node)) {
        dismissOutside(pressed);
      }
    },
    { signal, capture: true },
  );
}

export function behavior(root: HTMLElement, initial: LayerOptions): LayerHandle {
  trackModality();
  const layer: Layer = { root, options: initial };
  const before = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  stack.push(layer);
  listen();
  update();

  // 晚一帧聚焦:弹层这时才定好位、可见。
  const cancelFocus = frame(() => {
    const { initialFocus, modal } = layer.options;
    if (initialFocus === false || (!initialFocus && !modal)) return;
    let target = initialFocus?.();
    if (!target) {
      target = root.querySelector<HTMLElement>("[data-autofocus]") ?? focusables(stack.indexOf(layer))[0] ?? root;
      if (target === root && !root.hasAttribute("tabindex")) root.tabIndex = -1;
    }
    // 指针打开的弹层不该在第一项上画焦点环。
    target.focus({ preventScroll: true, focusVisible: lastInput() === "keyboard" } as FocusOptions);
  });

  return {
    isTop: () => stack[stack.length - 1] === layer,
    update(next) {
      const modal = layer.options.modal;
      layer.options = next;
      if (next.modal !== modal) update();
    },
    destroy() {
      const index = stack.indexOf(layer);
      if (index < 0) return;
      cancelFocus();
      stack.splice(index, 1);
      update();
      if (stack.length === 0) {
        listeners?.abort();
        listeners = null;
      }
      const { returnFocus } = layer.options;
      if (returnFocus === false) return;
      // 焦点已经被用户挪到别处(点了外面的输入框)就不抢回来。
      const focused = document.activeElement;
      if (focused && focused !== document.body && !contains(layer, focused)) return;
      (returnFocus?.() ?? before)?.focus({ preventScroll: true });
    },
  };
}
