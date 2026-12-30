import type { Behavior } from "@zerx-ui/core/behavior";
import {
  isMacPlatform,
  keyboardShortcutBehavior,
  type KbdTone,
  type KeyboardShortcutOptions,
} from "@zerx-ui/core/kbd";
import {
  computed,
  inject,
  onMounted,
  onScopeDispose,
  shallowRef,
  toValue,
  watch,
  type ExtractPublicPropTypes,
  type InjectionKey,
  type MaybeRefOrGetter,
  type PropType,
  type Ref,
} from "vue";

export const kbdProps = {
  /** `inverted` 用于深色表面。 */
  tone: String as PropType<KbdTone>,
};

export const kbdGroupProps = {
  /** 字符串按快捷键写法解析并换算成平台字符;数组每项一个键帽,原样显示。 */
  keys: { type: [String, Array] as PropType<string | readonly string[]>, required: true as const },
  tone: String as PropType<KbdTone>,
};

export const shortcutPlatformProps = {
  /** 服务端渲染时按哪个平台显示;不传按 Mac。 */
  mac: { type: Boolean, default: undefined },
};

export type KbdProps = ExtractPublicPropTypes<typeof kbdProps>;
export type KbdGroupProps = ExtractPublicPropTypes<typeof kbdGroupProps>;
export type ShortcutPlatformProps = ExtractPublicPropTypes<typeof shortcutPlatformProps>;

export const macKey: InjectionKey<Readonly<Ref<boolean>>> = Symbol("zx-mac");

/** 服务端渲染与水合用 `fallback`,挂载后换成实际平台。 */
export function platformRef(fallback: () => boolean): Readonly<Ref<boolean>> {
  const mounted = shallowRef(false);
  onMounted(() => (mounted.value = true));
  return computed(() => (mounted.value ? isMacPlatform(fallback()) : fallback()));
}

/** 键帽按哪个平台画:取外层 `ShortcutPlatform` 的,没有就按默认规则。 */
export function useMac(): Readonly<Ref<boolean>> {
  return inject(macKey, null) ?? platformRef(() => true);
}

export interface UseKeyboardShortcutOptions {
  /** 默认 `true`。 */
  enabled?: boolean;
  /** 只在焦点位于该元素内时响应,可以直接传模板 ref。不传表示整个页面。 */
  scope?: MaybeRefOrGetter<Element | null>;
  /** 按住时重复触发。 */
  repeat?: boolean;
}

/** 监听与 `KbdGroup` 相同写法的组合键;`null` 不监听。在 `setup` 里调用。 */
export function useKeyboardShortcut(
  shortcut: MaybeRefOrGetter<string | null>,
  handler: (event: KeyboardEvent) => void,
  options: MaybeRefOrGetter<UseKeyboardShortcutOptions> = {},
): void {
  function resolve(): KeyboardShortcutOptions {
    const { enabled, repeat, scope } = toValue(options);
    return {
      shortcut: toValue(shortcut),
      handler,
      enabled,
      repeat,
      scope: scope === undefined ? undefined : () => toValue(scope),
    };
  }
  let handle: Behavior<KeyboardShortcutOptions> | undefined;
  onMounted(() => (handle = keyboardShortcutBehavior(window, resolve())));
  watch(resolve, (next) => handle?.update(next), { flush: "post" });
  onScopeDispose(() => handle?.destroy());
}
