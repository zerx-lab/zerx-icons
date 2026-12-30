/**
 * Vue 侧与 core 行为对接的全部胶水。属性名与 HTML 一致(`class`、`tabindex`),
 * core 属性函数的结果直接 `v-bind`。
 */
import type { Behavior, BehaviorFactory } from "@zerx-ui/core/behavior";
import * as presence from "@zerx-ui/core/primitives/presence";
import {
  cloneVNode,
  Comment,
  computed,
  defineComponent,
  Fragment,
  getCurrentInstance,
  h,
  inject,
  nextTick,
  onBeforeUpdate,
  onMounted,
  onUpdated,
  shallowRef,
  Teleport,
  watch,
  type ComponentPublicInstance,
  type ComputedRef,
  type InjectionKey,
  type ObjectDirective,
  type ShallowRef,
  type VNode,
  type WritableComputedRef,
} from "vue";

export interface BehaviorBinding<H> {
  /** 模板里 `:ref="x.ref"`;挂在组件上时取它的根元素。 */
  ref: (target: Element | ComponentPublicInstance | null) => void;
  handle: () => H | null;
  /** 当前挂着的根元素。 */
  element: () => HTMLElement | null;
}

/**
 * 节点挂上时建行为,卸下时销毁,选项里用到的响应式值变化时 `update`。
 * `enabled` 为假时不建(比如弹层关闭中)。在 `setup` 里调用。
 */
export function useBehavior<E extends HTMLElement, O, H extends Behavior<O>>(
  factory: BehaviorFactory<E, O, H>,
  options: () => O,
  enabled: () => boolean = () => true,
): BehaviorBinding<H> {
  // 不能写 shallowRef<E | null>:E 未定时它的返回类型是展开不了的条件类型,watch 拿到的值对不上 E。
  const element = shallowRef<HTMLElement | null>(null);
  let handle: H | null = null;
  // 只能用一个 getter 当来源:来源数组里直接放 shallowRef,`enabled` 依赖一变,
  // 即使元素和开关都没变也会销毁重建,弹层会丢掉层级和焦点。
  watch(
    () => (enabled() ? element.value : null),
    (node, _previous, onCleanup) => {
      if (!node) return;
      const instance = factory(node as E, options());
      handle = instance;
      onCleanup(() => {
        instance.destroy();
        if (handle === instance) handle = null;
      });
    },
    { flush: "post" },
  );
  watch(options, (next) => handle?.update(next), { flush: "post" });
  return {
    ref: (target) => {
      let node = target && "$el" in target ? (target.$el as unknown) : target;
      // 多根组件(如 Tooltip)的 `$el` 是片段起点的占位节点(水合时是 `<!--[-->`),元素在它后面。
      // `v-if` 的占位注释不算,否则会挂到不相干的兄弟节点上。
      if (node instanceof Text || (node instanceof globalThis.Comment && node.data === "[")) node = node.nextElementSibling;
      element.value = node instanceof HTMLElement ? node : null;
    },
    handle: () => handle,
    element: () => element.value,
  };
}

/** `mounted = open || held`:关闭后节点保留到调用 `release`(行为的 `onExitComplete`)。 */
export function useHeld(open: () => boolean): { mounted: ComputedRef<boolean>; release: () => void } {
  const held = shallowRef(open());
  watch(
    open,
    (value) => {
      if (value) held.value = true;
    },
    { flush: "sync" },
  );
  return {
    mounted: computed(() => open() || held.value),
    release: () => {
      held.value = false;
    },
  };
}

/** 进退场。`mounted` 为真时渲染节点并挂上 `ref`:关闭后它保持为真直到退场播完。 */
export function usePresence(
  open: () => boolean,
  options: () => Omit<presence.PresenceOptions, "open"> = () => ({}),
): { mounted: ComputedRef<boolean>; ref: BehaviorBinding<unknown>["ref"] } {
  const { mounted, release } = useHeld(open);
  const { ref } = useBehavior(presence.behavior, () => ({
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
 * 受控与非受控:`value()` 不是 `undefined` 就受控。布尔 prop 要在 `withDefaults` 里
 * 默认为 `undefined`,否则 Vue 会把没传的值当 `false`。
 * `onChange` 里同时 `emit("update:x")` 和 `emit("xChange")`。
 */
export function useControllable<T>(
  value: () => T | undefined,
  defaultValue: T,
  onChange: (next: T) => void,
): WritableComputedRef<T> {
  const inner = shallowRef<T>(defaultValue);
  const read = (): T => {
    const outer = value();
    return outer === undefined ? inner.value : outer;
  };
  return computed({
    get: read,
    set(next) {
      if (Object.is(next, read())) return;
      if (value() === undefined) inner.value = next;
      onChange(next);
    },
  });
}

export interface FieldValue {
  /** 受控值;不传表示非受控,挂载后不再改写。 */
  value?: string | undefined;
  defaultValue?: string | undefined;
}

type TextControl = HTMLInputElement | HTMLTextAreaElement;

const composing = new WeakSet<Element>();

function writeValue(element: TextControl, value: string | undefined): void {
  if (value !== undefined && element.value !== value && !composing.has(element)) element.value = value;
}

/**
 * 文本框的值。不用 `:value`:Vue 在输入法组字时也会把值写回去,打断组字。
 * 受控时父级没接受新值,组件要重新渲染一次,这里才能把文字退回去。
 * 顺带让动态插入的 `autofocus` 元素聚焦(浏览器只处理页面首次载入时的)。
 */
export const vFieldValue: ObjectDirective<TextControl, FieldValue> = {
  created(element) {
    element.addEventListener("compositionstart", () => composing.add(element));
    element.addEventListener("compositionend", () => composing.delete(element));
  },
  beforeMount(element, { value: { value, defaultValue } }) {
    const initial = value ?? defaultValue;
    if (initial !== undefined) element.defaultValue = initial;
  },
  mounted(element, { value: { value } }) {
    writeValue(element, value);
    if (element.autofocus) element.focus();
  },
  updated(element, { value: { value } }) {
    writeValue(element, value);
  },
  getSSRProps({ value: { value, defaultValue } }) {
    const initial = value ?? defaultValue;
    return initial === undefined ? {} : { value: initial };
  },
};

/**
 * 要读补丁后 DOM 的行为用它:`update` 等这一轮渲染(含指令钩子)做完再调,组件因内部状态
 * 重新渲染、选项没变时也调。`useBehavior` 只在选项变化时调,且早于指令写入表单值。
 */
export function useRenderedBehavior<E extends HTMLElement, O>(
  factory: BehaviorFactory<E, O>,
  options: () => O,
): BehaviorBinding<Behavior<O>> {
  let current: Behavior<O> | null = null;
  let pending = false;
  function schedule(): void {
    if (pending) return;
    pending = true;
    void nextTick(() => {
      pending = false;
      current?.update(options());
    });
  }
  onUpdated(schedule);
  return useBehavior((node: E, initial: O): Behavior<O> => {
    const instance = factory(node, initial);
    current = instance;
    return {
      update: schedule,
      destroy() {
        instance.destroy();
        if (current === instance) current = null;
      },
    };
  }, options);
}

/**
 * 父组件有没有监听这些事件里的任意一个(写法是 `onFilesChange`、`onUpdate:files`)。
 * 用于“提供回调即启用功能”的部件。在 `setup` 里调用。
 */
export function useListening(...names: string[]): Readonly<ShallowRef<boolean>> {
  const instance = getCurrentInstance()!;
  const read = (): boolean => names.some((name) => instance.vnode.props?.[name] != null);
  const listening = shallowRef(read());
  onBeforeUpdate(() => (listening.value = read()));
  return listening;
}

/** 插槽里是否渲染出了内容:`v-if` 占位和空字符串不算。 */
export function hasContent(nodes: VNode[] | undefined): boolean {
  for (const node of nodes ?? []) {
    if (node.type === Comment) continue;
    if (node.type === Fragment) {
      if (hasContent(node.children as VNode[])) return true;
    } else if (typeof node.type !== "symbol" || String(node.children).trim() !== "") return true;
  }
  return false;
}

/**
 * 所在表面的级别,弹层面板向子树提供自己的级别;页面是 1。提供 getter,级别变了子树跟着变:
 * `inject(surfaceKey, () => 1)`。
 */
export const surfaceKey: InjectionKey<() => number> = Symbol("zx-surface");

/** 弹层挂载点;不提供就是 `body`。 */
export const portalKey: InjectionKey<HTMLElement> = Symbol("zx-portal");

/** `disabled` 时原地渲染。 */
export const Portal = defineComponent(
  (props: { disabled?: boolean }, { slots }) => {
    const target = inject(portalKey, null);
    const mounted = shallowRef(false);
    onMounted(() => (mounted.value = true));
    return () =>
      mounted.value || props.disabled
        ? h(Teleport, { to: target ?? "body", disabled: props.disabled }, slots.default?.() ?? [])
        : null;
  },
  { name: "ZxPortal", props: { disabled: Boolean } },
);

/** 第一个真正的节点;`<slot />` 转发和 `v-for` 会套一层 Fragment,要展开。 */
function firstNode(nodes: VNode[] | undefined): VNode | null {
  for (const node of nodes ?? []) {
    if (node.type === Comment) continue;
    if (node.type !== Fragment) return node;
    const inner = firstNode(node.children as VNode[]);
    if (inner) return inner;
  }
  return null;
}

/**
 * `asChild`:把属性和事件合到默认插槽的第一个元素上。事件两边都调(子元素的在先),
 * `class`、`style` 合并,值为 `undefined` 的属性不覆盖子元素的。
 * 要拿元素时传 `element-ref` 而不是 `ref`:它挂在子节点上,子节点换了元素也会跟着换。
 */
export const Slot = defineComponent(
  (_props, { attrs, slots }) =>
    () => {
      const child = firstNode(slots.default?.());
      if (!child) return null;
      const merged: Record<string, unknown> = {};
      for (const key in attrs) {
        const value = attrs[key];
        if (value !== undefined) merged[key === "elementRef" || key === "element-ref" ? "ref" : key] = value;
      }
      return cloneVNode(child, merged, true);
    },
  { name: "ZxSlot", inheritAttrs: false },
);

/**
 * 按标签名渲染原生元素。不能用 `<component :is="'button'">`:使用者全局注册了同名组件
 * (比如把本库的 Button 注册成 `Button`)时会解析到组件上。
 */
export const Tag = defineComponent(
  (props: { tag: string }, { slots }) =>
    () =>
      h(props.tag, slots.default?.()),
  { name: "ZxTag", props: ["tag"] },
);
