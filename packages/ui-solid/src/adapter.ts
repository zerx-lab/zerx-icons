/**
 * Solid 侧与 core 行为对接的全部胶水。属性名与 HTML 一致(`class`、`tabindex`),
 * core 属性函数的结果经 `domAttrs` 展开到元素上。
 */
import type { Attrs } from "@zerx-ui/core/attrs";
import type { Behavior, BehaviorFactory } from "@zerx-ui/core/behavior";
import * as presence from "@zerx-ui/core/primitives/presence";
import {
  children,
  createComponent,
  createComputed,
  createContext,
  createEffect,
  createMemo,
  createReaction,
  createRenderEffect,
  createSignal,
  mergeProps,
  on,
  onCleanup,
  untrack,
  useContext,
  type Accessor,
  type JSX,
  type ParentProps,
} from "solid-js";
import { Dynamic, isServer, Portal as SolidPortal, spread } from "solid-js/web";

export interface BehaviorBinding<E, H> {
  ref: (node: E) => void;
  handle: () => H | null;
}

/**
 * `ref` 挂到元素上:建行为,所在的渲染分支(如 `<Show>`)销毁时一起销毁,选项变化时 `update`。
 * `enabled` 为假时不建(比如弹层关闭中)。
 */
export function createBehavior<E extends Element, O, H extends Behavior<O>>(
  factory: BehaviorFactory<E, O, H>,
  options: Accessor<O>,
  enabled: Accessor<boolean> = () => true,
): BehaviorBinding<E, H> {
  let handle: H | null = null;
  // `enabled` 读到的值变了但结果没变时,不能销毁重建:弹层会丢掉层栈位置和焦点。
  const active = createMemo(enabled);
  return {
    // `ref` 在节点进文档前就调用了,等 effect 阶段再建;effect 归当前渲染分支所有。
    ref: (node) => {
      createEffect(() => {
        if (!active()) return;
        let next!: O;
        const read = () => {
          next = options();
        };
        // 先订阅再建行为:行为建立时同步回调改了状态(如 `onFallbackValue`),同样会传给 `update`。
        // 反应按用户 effect 调度,排在本轮 DOM 更新之后。
        const track = createReaction(() => {
          track(read);
          instance.update(next);
        });
        track(read);
        const instance = untrack(() => factory(node, next));
        handle = instance;
        onCleanup(() => {
          instance.destroy();
          if (handle === instance) handle = null;
        });
      });
    },
    handle: () => handle,
  };
}

/** 退场播完前保持挂载:节点放进 `<Show when={mounted()}>`,行为的 `onExitComplete` 调 `release`。 */
export function createHeld(open: Accessor<boolean>): { mounted: Accessor<boolean>; release: () => void } {
  const [held, setHeld] = createSignal(untrack(open));
  createComputed(() => {
    if (open()) setHeld(true);
  });
  return { mounted: () => open() || held(), release: () => setHeld(false) };
}

/** 进退场。`<Show when={x.mounted()}>` 里的节点挂 `x.ref`:关闭后保持为真直到退场播完。 */
export function createPresence(
  open: Accessor<boolean>,
  options: Accessor<Omit<presence.PresenceOptions, "open">> = () => ({}),
): { mounted: Accessor<boolean>; ref: (node: HTMLElement) => void } {
  const { mounted, release } = createHeld(open);
  const { ref } = createBehavior(presence.behavior, () => ({
    ...options(),
    open: open(),
    onExitComplete: () => {
      release();
      options().onExitComplete?.();
    },
  }));
  return { mounted, ref };
}

/**
 * 给 `<For>` 用的列表:换序时 Solid 会挪动节点,焦点随之丢掉(React 提交后会自动放回),这里照样放回去。
 */
export function keepFocus<T>(list: Accessor<T>): Accessor<T> {
  let focused: Element | null = null;
  const tracked = createMemo(() => {
    const next = list();
    if (!isServer) focused = document.activeElement;
    return next;
  });
  createEffect(
    on(
      tracked,
      () => {
        // 只在焦点掉回页面本体时放回,别处主动拿走的焦点不抢。
        if (focused instanceof HTMLElement && focused.isConnected && document.activeElement === document.body) {
          focused.focus({ preventScroll: true });
        }
      },
      { defer: true },
    ),
  );
  return tracked;
}

/** 受控与非受控:`value()` 不是 `undefined` 就受控。 */
export function createControllable<T>(
  value: Accessor<T | undefined>,
  defaultValue: T,
  onChange?: (next: T) => void,
): [Accessor<T>, (next: T) => void] {
  const [inner, setInner] = createSignal<T>(defaultValue);
  const read = (): T => {
    const outer = value();
    return outer === undefined ? inner() : outer;
  };
  const set = (next: T) => {
    if (Object.is(next, untrack(read))) return;
    if (untrack(value) === undefined) setInner(() => next);
    onChange?.(next);
  };
  return [read, set];
}

const PAGE_SURFACE: Accessor<number> = () => 1;

/**
 * 当前所在表面的级别,页面是 1。自带表面的部件(对话框面板、弹层)向子树提供新的级别。
 * 值是取值函数:级别会变(侧栏浮出时抬高),在要用的响应式位置调用。
 */
export const SurfaceContext = createContext(PAGE_SURFACE);

export interface TextValueBinding {
  /** 挂载时的文字:写在 input 的 `value`(textarea 写在子节点)上,服务端渲染要它。 */
  initial: string | undefined;
  ref: (node: HTMLInputElement | HTMLTextAreaElement) => void;
  /** 在 `input` 事件里调用。 */
  input: (next: string) => void;
}

/** 文本控件的受控与非受控:`value()` 不是 `undefined` 时元素上的文字跟随它。 */
export function createTextValue(
  value: Accessor<string | undefined>,
  defaultValue: string | undefined,
  onChange: (next: string) => void,
): TextValueBinding {
  const initial = untrack(value) ?? defaultValue;
  let element: HTMLInputElement | HTMLTextAreaElement | undefined;
  let composing = false;
  // 输入法组字期间写回会打断组字。
  const write = () => {
    const next = value();
    if (next !== undefined && !composing && element && element.value !== next) element.value = next;
  };
  // 渲染阶段写:行为的 `update`(用户 effect)里量高度时,文字已经是新的。
  createRenderEffect(write);
  return {
    initial,
    ref: (node) => {
      element = node;
      // 表单重置回到的值。
      if (initial !== undefined) node.defaultValue = initial;
      node.addEventListener("compositionstart", () => (composing = true));
      node.addEventListener("compositionend", () => {
        composing = false;
        write();
      });
    },
    input: (next) => {
      onChange(next);
      // 父级没接受新值时退回去。
      write();
    },
  };
}

/** 弹层挂载点;不提供就是 `document.body`。 */
export const PortalContext = createContext<HTMLElement>();

export function Portal(props: ParentProps): JSX.Element {
  const target = useContext(PortalContext);
  return createComponent(SolidPortal, {
    get mount() {
      return target ?? document.body;
    },
    get children() {
      return props.children;
    },
  });
}

/** core 的 `Attrs.role` 是 `string`,Solid 的元素类型只收 ARIA 角色表:只收窄类型,值不变。 */
export function domAttrs(attrs: Attrs): Attrs & Pick<JSX.AriaAttributes, "role"> {
  return attrs as Attrs & Pick<JSX.AriaAttributes, "role">;
}

/** `asChild` 渲染函数收到的属性,能展开到任何元素或组件上。 */
export type SlotProps = Omit<JSX.HTMLAttributes<HTMLElement>, "ref"> & { ref?: (node: HTMLElement) => void };

/** 组件自己的 `ref` 与使用者的合在一起。 */
export function mergeRefs<E extends Element>(
  own: (node: E) => void,
  user: E | ((node: E) => void) | undefined,
): (node: E) => void {
  return (node) => {
    own(node);
    if (typeof user === "function") user(node);
  };
}

/** 先调使用者的处理函数时用;Solid 允许写成 `[handler, data]`。 */
export function callHandler<E>(
  handler: ((event: E) => void) | { 0: (data: never, event: E) => void; 1: unknown } | undefined,
  event: E,
): void {
  if (typeof handler === "function") handler(event);
  else handler?.[0](handler[1] as never, event);
}

/**
 * 部件不渲染自己的元素时(Tooltip、DropdownTrigger):行为和属性挂到唯一的子元素上。
 * 返回要渲染的 `content` 和当前的 `element`(服务端恒为 `undefined`)。
 */
export function createChildElement(
  child: Accessor<JSX.Element>,
  ref: (node: HTMLElement) => void,
  attrs: Accessor<Attrs>,
): { content: Accessor<JSX.Element>; element: Accessor<HTMLElement | undefined> } {
  const content = children(child);
  // 用 memo:结果还是同一个节点时不能让行为销毁重建。
  const element = createMemo(() => {
    if (isServer) return undefined;
    const resolved = content();
    // 子元素自带 Tooltip 时解析出的是数组,元素之外只有 Portal 的占位。
    const node = Array.isArray(resolved) ? resolved.find((item) => item instanceof HTMLElement) : resolved;
    return node instanceof HTMLElement ? node : undefined;
  });
  // 子元素自己写的属性优先(与 React 的 Slot 一致),要在部件写属性之前记下来。
  const own = createMemo(() => element()?.getAttributeNames() ?? []);
  // 行为在渲染阶段登记,才排在同一批挂载的弹层行为前面;属性走 effect,水合期间写不进 DOM。
  createRenderEffect(() => {
    const node = element();
    if (node) ref(node);
  });
  createEffect(() => {
    const node = element();
    if (!node) return;
    const taken = untrack(own);
    const rest = () => Object.fromEntries(Object.entries(attrs()).filter(([name]) => !taken.includes(name)));
    spread(node, mergeProps(rest), false, true);
  });
  return { content, element };
}

/**
 * `asChild`:传了渲染函数就把属性(含 `ref`、事件)交给它,否则渲染 `tag`。
 * `props` 里的 getter 原样传下去,保持响应式。
 */
export function slot<P extends object>(
  tag: keyof JSX.HTMLElementTags,
  asChild: ((props: P) => JSX.Element) | undefined,
  props: P,
): JSX.Element {
  if (asChild) return asChild(props);
  return createComponent(Dynamic, mergeProps({ component: tag }, props) as Parameters<typeof Dynamic>[0]);
}
