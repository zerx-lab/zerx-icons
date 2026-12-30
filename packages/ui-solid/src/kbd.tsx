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
  children,
  createContext,
  createEffect,
  createSignal,
  For,
  onCleanup,
  onMount,
  splitProps,
  useContext,
  type Accessor,
  type JSX,
} from "solid-js";
import { domAttrs } from "./adapter.ts";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/kbd.css";

export type { KbdTone };

export type KbdProps = JSX.HTMLAttributes<HTMLElement> & {
  tone?: KbdTone;
};

export function Kbd(props: KbdProps): JSX.Element {
  const [local, rest] = splitProps(props, ["tone", "class", "children"]);
  // 只解析一次:决定字体要读内容,渲染也要读。
  const content = children(() => local.children);
  const attrs = () => {
    const text = content();
    return domAttrs(kbdAttrs({ tone: local.tone, text: typeof text === "string" ? text : undefined }));
  };
  return (
    <kbd {...rest} {...attrs()} class={cx("zx-kbd", local.class)}>
      {content()}
    </kbd>
  );
}

const ShortcutPlatformContext = createContext<ShortcutPlatformOptions>({});

export type ShortcutPlatformProps = ShortcutPlatformOptions & {
  children?: JSX.Element;
};

export function ShortcutPlatform(props: ShortcutPlatformProps): JSX.Element {
  return <ShortcutPlatformContext.Provider value={props}>{props.children}</ShortcutPlatformContext.Provider>;
}

/** 画键帽按哪个平台:服务端渲染与水合用 `ShortcutPlatform` 的值,挂载后换成本机的。 */
export function createShortcutMac(): Accessor<boolean> {
  const platform = useContext(ShortcutPlatformContext);
  const [mac, setMac] = createSignal(platform.mac ?? true);
  onMount(() => setMac(isMacPlatform()));
  return mac;
}

export type KbdGroupProps = Omit<JSX.HTMLAttributes<HTMLSpanElement>, "children"> & KbdGroupOptions;

export function KbdGroup(props: KbdGroupProps): JSX.Element {
  const [local, rest] = splitProps(props, ["keys", "tone", "class"]);
  const mac = createShortcutMac();
  return (
    <span {...rest} {...domAttrs(kbdGroupAttrs())} class={cx("zx-kbd-group", local.class)} dir="ltr">
      <For each={kbdGroupCaps(local.keys, mac())}>
        {(cap) => <kbd {...domAttrs(kbdAttrs({ tone: local.tone, text: cap }))}>{cap}</kbd>}
      </For>
    </span>
  );
}

export type CreateKeyboardShortcutOptions = Pick<KeyboardShortcutOptions, "enabled" | "scope" | "repeat">;

/**
 * 按下 `shortcut` 时调用 `handler`。`shortcut` 可以是取值函数;`options` 的字段写成 getter 就是响应式的。
 * `scope` 传函数:`{ scope: () => element }`。
 */
export function createKeyboardShortcut(
  shortcut: string | null | Accessor<string | null>,
  handler: (event: KeyboardEvent) => void,
  options: CreateKeyboardShortcutOptions = {},
): void {
  let behavior: Behavior<KeyboardShortcutOptions> | undefined;
  createEffect(() => {
    const next: KeyboardShortcutOptions = {
      shortcut: typeof shortcut === "function" ? shortcut() : shortcut,
      handler,
      enabled: options.enabled,
      scope: options.scope,
      repeat: options.repeat,
    };
    if (behavior) behavior.update(next);
    else behavior = keyboardShortcutBehavior(window, next);
  });
  onCleanup(() => behavior?.destroy());
}
