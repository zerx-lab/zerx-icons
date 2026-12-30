import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/kbd.css";
import { cx } from "@zerx-ui/core/attrs";
import type { Behavior } from "@zerx-ui/core/behavior";
import {
  isMacPlatform,
  kbdAttrs,
  kbdGroupAttrs,
  kbdGroupCaps,
  keyboardShortcutBehavior,
  type KbdGroupOptions,
  type KbdTone,
  type KeyboardShortcutOptions,
  type ShortcutPlatformOptions,
} from "@zerx-ui/core/kbd";
import {
  createContext,
  useContext,
  useEffect,
  useLayoutEffect,
  useRef,
  useSyncExternalStore,
  type ComponentPropsWithRef,
  type ReactNode,
  type RefObject,
} from "react";
import { reactProps } from "./adapter.ts";

export type { KbdTone } from "@zerx-ui/core/kbd";

export type KbdProps = ComponentPropsWithRef<"kbd"> & { tone?: KbdTone };

export function Kbd({ tone, className, children, ...props }: KbdProps): ReactNode {
  const attrs = reactProps(kbdAttrs({ tone, text: typeof children === "string" ? children : undefined }));
  return (
    // 平台换算出的字符在服务端和客户端可能不同。
    <kbd suppressHydrationWarning {...props} {...attrs} className={cx(attrs.className, className)}>
      {children}
    </kbd>
  );
}

export type KbdGroupProps = Omit<ComponentPropsWithRef<"span">, "children"> & KbdGroupOptions;

export function KbdGroup({ keys, tone, className, ...props }: KbdGroupProps): ReactNode {
  const mac = useShortcutMac();
  const attrs = reactProps(kbdGroupAttrs());
  return (
    <span {...props} {...attrs} className={cx(attrs.className, className)} dir="ltr">
      {kbdGroupCaps(keys, mac).map((cap, index) => (
        <Kbd key={`${cap}-${index}`} tone={tone}>
          {cap}
        </Kbd>
      ))}
    </span>
  );
}

const PlatformContext = createContext<boolean | undefined>(undefined);
const subscribeNever = () => () => {};

export type ShortcutPlatformProps = ShortcutPlatformOptions & { children?: ReactNode };

export function ShortcutPlatform({ mac, children }: ShortcutPlatformProps): ReactNode {
  return <PlatformContext value={mac}>{children}</PlatformContext>;
}

/** 画键帽按哪个平台:服务端渲染与水合用 `ShortcutPlatform` 的值,之后用实际平台。 */
export function useShortcutMac(): boolean {
  const server = useContext(PlatformContext) ?? true;
  return useSyncExternalStore(subscribeNever, isMacPlatform, () => server);
}

export interface UseKeyboardShortcutOptions {
  /** 默认 `true`。 */
  enabled?: boolean;
  /** 只在焦点位于该元素内时响应;不传表示整个页面。 */
  scope?: Element | RefObject<Element | null> | null;
  repeat?: boolean;
}

export function useKeyboardShortcut(
  shortcut: string | null,
  handler: (event: KeyboardEvent) => void,
  { enabled, scope, repeat }: UseKeyboardShortcutOptions = {},
): void {
  const options: KeyboardShortcutOptions = {
    shortcut,
    handler,
    enabled,
    repeat,
    // ref 在按键时才读。
    scope: scope && "current" in scope ? () => scope.current : scope,
  };
  const latest = useRef(options);
  const behavior = useRef<Behavior<KeyboardShortcutOptions> | null>(null);
  useLayoutEffect(() => {
    latest.current = options;
    behavior.current?.update(options);
  });
  useEffect(() => {
    const instance = keyboardShortcutBehavior(window, latest.current);
    behavior.current = instance;
    return () => {
      instance.destroy();
      behavior.current = null;
    };
  }, []);
}
