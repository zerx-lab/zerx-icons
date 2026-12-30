/** React 侧与 core 行为对接的全部胶水:组件里只写标记和状态绑定。 */
import { cx, type Attrs } from "@zerx-ui/core/attrs";
import type { Behavior, BehaviorFactory } from "@zerx-ui/core/behavior";
import * as presence from "@zerx-ui/core/primitives/presence";
import {
  Children,
  cloneElement,
  createContext,
  useCallback,
  useContext,
  useInsertionEffect,
  useLayoutEffect,
  useRef,
  useState,
  useSyncExternalStore,
  type CSSProperties,
  type HTMLAttributes,
  type ReactElement,
  type ReactNode,
  type Ref,
  type RefCallback,
  type RefObject,
} from "react";
import { createPortal } from "react-dom";

/**
 * 返回 `[ref, handle]`。节点挂上时建行为,卸下时销毁,每次渲染后 `update`。
 * `factory` 要是稳定的函数(core 的 `behavior`)。`enabled` 为 `false` 时不建(比如弹层关闭中)。
 */
export function useBehavior<E extends Element, O, H extends Behavior<O>>(
  factory: BehaviorFactory<E, O, H>,
  options: O,
  enabled = true,
): [RefCallback<E>, RefObject<H | null>] {
  const latest = useRef(options);
  const handle = useRef<H | null>(null);
  // 插入阶段写:早于 ref 回调,节点挂上时拿到的就是本次渲染的选项。
  useInsertionEffect(() => {
    latest.current = options;
  });
  useLayoutEffect(() => {
    handle.current?.update(options);
  });
  const ref = useCallback<RefCallback<E>>(
    (node) => {
      if (!node || !enabled) return;
      const instance = factory(node, latest.current);
      handle.current = instance;
      return () => {
        instance.destroy();
        if (handle.current === instance) handle.current = null;
      };
    },
    [factory, enabled],
  );
  return [ref, handle];
}

/**
 * 进退场。`mounted` 为真时渲染节点并挂上 `ref`:关闭后它保持为真直到退场播完。
 */
export function usePresence(options: presence.PresenceOptions): { mounted: boolean; ref: RefCallback<HTMLElement> } {
  const [held, setHeld] = useState(options.open);
  if (options.open && !held) setHeld(true);
  const [ref] = useBehavior(presence.behavior, {
    ...options,
    onExitComplete: () => {
      setHeld(false);
      options.onExitComplete?.();
    },
  });
  return { mounted: options.open || held, ref };
}

/** 受控与非受控:`value` 不是 `undefined` 就受控。 */
export function useControllable<T>(
  value: T | undefined,
  defaultValue: T,
  onChange?: (next: T) => void,
): [T, (next: T | ((previous: T) => T)) => void] {
  const [inner, setInner] = useState(defaultValue);
  const current = value === undefined ? inner : value;
  const latest = useRef({ current, controlled: value !== undefined, onChange });
  useInsertionEffect(() => {
    latest.current = { current, controlled: value !== undefined, onChange };
  });
  const set = useCallback((next: T | ((previous: T) => T)) => {
    const state = latest.current;
    const resolved = typeof next === "function" ? (next as (previous: T) => T)(state.current) : next;
    if (Object.is(resolved, state.current)) return;
    if (!state.controlled) {
      state.current = resolved;
      setInner(() => resolved);
    }
    state.onChange?.(resolved);
  }, []);
  return [current, set];
}

/** 弹层挂载点;不给就是 `document.body`。 */
export const PortalContext = createContext<HTMLElement | null>(null);

const subscribeNever = () => () => {};

export function Portal({ children }: { children: ReactNode }): ReactNode {
  const target = useContext(PortalContext);
  // 服务端与水合的那一次不渲染。
  const client = useSyncExternalStore(subscribeNever, () => true, () => false);
  return client ? createPortal(children, target ?? document.body) : null;
}

/** 把节点交给一个 ref,返回撤销它的函数。 */
function attachRef<E>(ref: Ref<E> | undefined, node: E | null): (() => void) | undefined {
  if (typeof ref === "function") {
    const cleanup = ref(node);
    return typeof cleanup === "function" ? cleanup : () => void ref(null);
  }
  if (!ref) return undefined;
  ref.current = node;
  return () => {
    ref.current = null;
  };
}

export function mergeRefs<E>(...refs: (Ref<E> | undefined)[]): RefCallback<E> {
  return (node) => {
    const cleanups = refs.map((ref) => attachRef(ref, node));
    return () => {
      for (const cleanup of cleanups) cleanup?.();
    };
  };
}

interface Binding<E> {
  ref: Ref<E> | undefined;
  detach: (() => void) | undefined;
}

/**
 * 一个节点上挂多个 ref(几个行为加调用方的 ref)。返回的函数身份不变:
 * 某一项换了(比如内联的回调 ref)只撤销并重挂它自己,别的不动,行为不会跟着重建。
 * 每次渲染传入的个数要一致。
 */
export function useMergedRefs<E>(...refs: (Ref<E> | undefined)[]): RefCallback<E> {
  const latest = useRef(refs);
  const mounted = useRef<{ node: E; bindings: Binding<E>[] } | null>(null);
  useInsertionEffect(() => {
    latest.current = refs;
  });
  useLayoutEffect(() => {
    const target = mounted.current;
    if (!target) return;
    refs.forEach((ref, index) => {
      const binding = target.bindings[index];
      if (!binding || binding.ref === ref) return;
      binding.detach?.();
      target.bindings[index] = { ref, detach: attachRef(ref, target.node) };
    });
  });
  return useCallback<RefCallback<E>>((node) => {
    if (!node) return;
    const target = { node, bindings: latest.current.map((ref) => ({ ref, detach: attachRef(ref, node) })) };
    mounted.current = target;
    return () => {
      for (const binding of target.bindings) binding.detach?.();
      if (mounted.current === target) mounted.current = null;
    };
  }, []);
}

/**
 * `asChild`:把属性、事件和 `ref` 合到唯一的子元素上。子元素自己的属性优先,值为 `undefined`
 * 的不算;`className`/`style` 合并;同名事件先调子元素的,它没有 `preventDefault` 才调组件的。
 */
export function Slot({ children, ref, ...props }: HTMLAttributes<HTMLElement> & { ref?: Ref<HTMLElement> }): ReactNode {
  const child = Children.only(children) as ReactElement<Record<string, unknown>>;
  const own = child.props;
  const merged: Record<string, unknown> = { ...props };
  for (const [key, theirs] of Object.entries(own)) {
    if (theirs === undefined) continue;
    const value = merged[key];
    if (key === "className") {
      merged[key] = cx(value as string | undefined, theirs as string);
    } else if (key === "style") {
      merged[key] = { ...(value as CSSProperties | undefined), ...(theirs as CSSProperties) };
    } else if (/^on[A-Z]/.test(key) && typeof value === "function" && typeof theirs === "function") {
      merged[key] = (event: { defaultPrevented?: boolean }) => {
        (theirs as (e: unknown) => void)(event);
        if (!event.defaultPrevented) (value as (e: unknown) => void)(event);
      };
    } else {
      merged[key] = theirs;
    }
  }
  merged.ref = useMergedRefs(ref, own.ref as Ref<HTMLElement> | undefined);
  return cloneElement(child, merged);
}

export type ReactAttrs = Omit<Attrs, "class" | "tabindex"> & { className?: string; tabIndex?: number };

/** core 属性函数的结果换成 React 的属性名。值为 `undefined` 的不写,不盖掉外层传来的同名属性。 */
export function reactProps(attrs: Attrs): ReactAttrs {
  const props: Record<string, unknown> = {};
  for (const [name, value] of Object.entries(attrs)) {
    if (value !== undefined) props[name === "class" ? "className" : name === "tabindex" ? "tabIndex" : name] = value;
  }
  return props as ReactAttrs;
}
