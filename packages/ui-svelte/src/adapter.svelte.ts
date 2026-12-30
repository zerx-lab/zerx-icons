/**
 * Svelte 侧与 core 行为对接的全部胶水(Portal 另见 `Portal.svelte`)。
 * 属性名与 HTML 一致(`class`、`tabindex`),core 属性函数的结果直接展开。
 *
 * `asChild` 的写法:组件接收 `child?: Snippet<[ChildProps]>`,
 * 有就 `{@render child(props)}`,否则渲染默认元素;行为用 `attachmentProps` 放进 `props`。
 */
import type { Behavior, BehaviorFactory } from "@zerx-ui/core/behavior";
import * as presence from "@zerx-ui/core/primitives/presence";
import { getContext, setContext, untrack } from "svelte";
import { createAttachmentKey, type Attachment } from "svelte/attachments";

/**
 * 用作 `{@attach behavior(...)}`:节点挂上时建行为,移除时销毁,选项变化时 `update`。
 * `enabled` 为假时不建;`onHandle` 拿到句柄(卸下时给 `null`)。
 */
export function behavior<E extends Element, O, H extends Behavior<O>>(
  factory: BehaviorFactory<E, O, H>,
  options: () => O,
  { enabled, onHandle }: { enabled?: () => boolean; onHandle?: (handle: H | null) => void } = {},
): Attachment<E> {
  // 经 derived:`enabled` 读到的东西变了但结果没变时不重建行为。
  const active = $derived(enabled ? enabled() : true);
  return (node) => {
    if (!active) return;
    const instance = untrack(() => factory(node, options()));
    untrack(() => onHandle?.(instance));
    $effect(() => {
      const next = options();
      untrack(() => instance.update(next));
    });
    return () => {
      instance.destroy();
      onHandle?.(null);
    };
  };
}

/** 交给 `child` 片段的属性,展开到唯一子元素上。 */
// 展开到元素上时 Svelte 只认 attachment 这一种 symbol 键,类型要和元素属性的 symbol 索引一致。
export type ChildProps = Record<string, unknown> & Record<symbol, Attachment<HTMLElement> | false | null | undefined>;

const attachmentKeys = new WeakMap<object, symbol>();

/** 把 attachment 变成可展开到元素上的属性。 */
export function attachmentProps<E extends Element>(attachment: Attachment<E>): Record<symbol, Attachment<E>> {
  // 同一个 attachment 固定用同一个键:键一换,Svelte 就卸掉重挂,行为跟着重建。
  let key = attachmentKeys.get(attachment);
  if (!key) attachmentKeys.set(attachment, (key = createAttachmentKey()));
  return { [key]: attachment };
}

/**
 * 打开时挂载,关闭后保留到调用 `release()`(行为的 `onExitComplete`)。
 * 在组件初始化时调用。
 */
export function createHeld(open: () => boolean): { readonly mounted: boolean; release: () => void } {
  let held = $state(untrack(open));
  $effect.pre(() => {
    if (open()) held = true;
  });
  return {
    get mounted() {
      return open() || held;
    },
    release: () => {
      held = false;
    },
  };
}

/**
 * 进退场,在组件初始化时调用。`mounted` 为真时渲染节点并 `{@attach x.attach}`:
 * 关闭后它保持为真直到退场播完。
 */
export function createPresence(
  open: () => boolean,
  options: () => Omit<presence.PresenceOptions, "open"> = () => ({}),
): { readonly mounted: boolean; attach: Attachment<HTMLElement> } {
  const held = createHeld(open);
  return {
    get mounted() {
      return held.mounted;
    },
    attach: behavior(presence.behavior, () => ({
      ...options(),
      open: open(),
      onExitComplete: () => {
        held.release();
        options().onExitComplete?.();
      },
    })),
  };
}

/**
 * 受控与非受控:组件里 `let { value = $bindable(), defaultValue } = $props()`,
 * 没传 `value` 时读默认值,改动写回 prop(支持 `bind:value`)并回调。
 */
export function controllable<T>(
  get: () => T | undefined,
  set: (next: T) => void,
  defaultValue: () => T,
  onChange?: (next: T) => void,
): { current: T } {
  const read = (): T => {
    const value = get();
    return value === undefined ? defaultValue() : value;
  };
  return {
    get current() {
      return read();
    },
    set current(next: T) {
      if (Object.is(next, read())) return;
      set(next);
      onChange?.(next);
    },
  };
}

const portalKey = Symbol("zx-portal");

/** 弹层挂载点;不设置就是 `document.body`。 */
export function setPortalTarget(target: () => HTMLElement | null): void {
  setContext(portalKey, target);
}

export function portalTarget(): () => HTMLElement | null {
  return getContext<(() => HTMLElement | null) | undefined>(portalKey) ?? (() => null);
}

/** `mount()` 的根组件拿不到 `setContext`,用它作 `context`。 */
export function portalContext(target: HTMLElement): Map<symbol, () => HTMLElement> {
  return new Map([[portalKey, () => target]]);
}

/**
 * `asChild` 合并:靠后的覆盖靠前的,值为 `undefined` 的不参与;`class` 与 `style` 拼接,
 * 同名事件依次调用(前面的 `preventDefault` 会挡住后面的)。使用者的写在前面。
 */
export function mergeProps(...sources: (Record<string | symbol, unknown> | undefined)[]): ChildProps {
  const merged: Record<string | symbol, unknown> = {};
  for (const source of sources) {
    if (!source) continue;
    for (const key of Reflect.ownKeys(source)) {
      const next = source[key];
      if (next === undefined) continue;
      const previous = merged[key];
      if (key === "class" && previous) {
        // 对象与数组写法交给 Svelte 自己展开。
        merged[key] = typeof previous === "string" && typeof next === "string" ? `${previous} ${next}` : [previous, next];
      } else if (key === "style" && previous && next) {
        merged[key] = `${previous as string};${next as string}`;
      } else if (typeof key === "string" && key.startsWith("on") && typeof previous === "function" && typeof next === "function") {
        merged[key] = (event: Event) => {
          (previous as (e: Event) => void)(event);
          if (!event.defaultPrevented) (next as (e: Event) => void)(event);
        };
      } else {
        merged[key] = next;
      }
    }
  }
  return merged as ChildProps;
}
