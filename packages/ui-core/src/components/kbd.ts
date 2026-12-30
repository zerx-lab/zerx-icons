/**
 * Kbd 的框架无关部分。样式在 `styles/kbd.css`,手感记录在 `components/kbd/craft.md`。
 *
 * 标记(各框架必须一致):
 *
 * ```
 * Kbd
 * <kbd {...kbdAttrs({ tone, text })}>{children}</kbd>
 *     `text`:children 是纯字符串时传它,决定用等宽还是无衬线字体。
 *
 * KbdGroup
 * <span {...kbdGroupAttrs()} dir="ltr">
 *   按 kbdGroupCaps(keys, mac) 逐项:<kbd {...kbdAttrs({ tone, text: cap })}>{cap}</kbd>
 * </span>
 * ```
 *
 * 键帽只做展示:不可聚焦,没有行为。放进控件当提示时,给外层加 `aria-hidden="true"`,
 * 并在控件上写 `aria-keyshortcuts={ariaKeyShortcuts(caps)}`。
 *
 * ShortcutPlatform:不渲染元素,只向后代提供 `mac`。服务端渲染与水合用 `mac ?? true`,
 * 挂载后换成 `isMacPlatform()`;字符不一致不报水合警告(React 在每个 `<kbd>` 上写
 * `suppressHydrationWarning`)。列表的 key 用 `${cap}-${index}`。
 *
 * useKeyboardShortcut:不渲染任何东西。挂载时 `keyboardShortcutBehavior(window, options)`,
 * 每次选项变化调 `update`,卸载时 `destroy`。
 */
import type { Attrs } from "../attrs";
import type { Behavior } from "../behavior";

export type KbdTone = "default" | "inverted";

export interface KbdOptions {
  tone?: KbdTone;
  /** 键帽里的文字;内容不是纯字符串时不传。 */
  text?: string;
}

export interface KbdGroupOptions {
  /** 字符串按快捷键写法解析并换算成平台字符;数组每项一个键帽,原样显示。 */
  keys: string | readonly string[];
  tone?: KbdTone;
}

export interface ShortcutPlatformOptions {
  /** 服务端渲染时按哪个平台显示;不传按 Mac。 */
  mac?: boolean;
}

export interface KeyboardShortcutOptions {
  /** 与 KbdGroup 相同写法的组合键;null 或空串不监听。 */
  shortcut: string | null;
  handler: (event: KeyboardEvent) => void;
  enabled?: boolean;
  /**
   * 只在焦点位于该元素内时响应。不传(undefined)表示整个页面;
   * 传了但当前是 null(元素还没挂载)时不响应。
   */
  scope?: Element | null | (() => Element | null);
  repeat?: boolean;
}

export function kbdAttrs({ tone = "default", text }: KbdOptions = {}): Attrs {
  return {
    class: "zx-kbd",
    "data-tone": tone,
    // 等宽字体里的 ⌘ 和箭头比字母小。
    "data-font": text !== undefined && !/[a-z0-9]/i.test(text) ? "sans" : undefined,
  };
}

export function kbdGroupAttrs(): Attrs {
  return { class: "zx-kbd-group" };
}

type Modifier = "mod" | "meta" | "ctrl" | "alt" | "shift";

const MODIFIERS = new Map<string, Modifier>([
  ["mod", "mod"],
  ["cmd", "meta"],
  ["command", "meta"],
  ["meta", "meta"],
  ["win", "meta"],
  ["super", "meta"],
  ["ctrl", "ctrl"],
  ["control", "ctrl"],
  ["alt", "alt"],
  ["option", "alt"],
  ["opt", "alt"],
  ["shift", "shift"],
]);

/** 键名别名,值是小写的 `KeyboardEvent.key`。 */
const KEY_ALIASES = new Map<string, string>([
  ["esc", "escape"],
  ["return", "enter"],
  ["space", " "],
  ["spacebar", " "],
  ["up", "arrowup"],
  ["down", "arrowdown"],
  ["left", "arrowleft"],
  ["right", "arrowright"],
  ["del", "delete"],
  ["plus", "+"],
]);

const CAP_LABELS = new Map<string, readonly [mac: string, other: string]>([
  ["mod", ["⌘", "Ctrl"]],
  ["meta", ["⌘", "Win"]],
  ["ctrl", ["⌃", "Ctrl"]],
  ["alt", ["⌥", "Alt"]],
  ["shift", ["⇧", "Shift"]],
  ["enter", ["↵", "Enter"]],
  ["escape", ["Esc", "Esc"]],
  ["backspace", ["⌫", "Backspace"]],
  ["delete", ["⌦", "Del"]],
  ["tab", ["⇥", "Tab"]],
  [" ", ["Space", "Space"]],
  ["arrowup", ["↑", "↑"]],
  ["arrowdown", ["↓", "↓"]],
  ["arrowleft", ["←", "←"]],
  ["arrowright", ["→", "→"]],
]);

const ARIA_NAMES = new Map<string, string>([
  ["⌘", "Meta"],
  ["cmd", "Meta"],
  ["win", "Meta"],
  ["⇧", "Shift"],
  ["⌥", "Alt"],
  ["option", "Alt"],
  ["⌃", "Control"],
  ["ctrl", "Control"],
  ["↵", "Enter"],
  ["⏎", "Enter"],
  ["return", "Enter"],
  ["⌫", "Backspace"],
  ["⌦", "Delete"],
  ["del", "Delete"],
  ["⇥", "Tab"],
  ["⎋", "Escape"],
  ["esc", "Escape"],
  ["↑", "ArrowUp"],
  ["↓", "ArrowDown"],
  ["←", "ArrowLeft"],
  ["→", "ArrowRight"],
  ["␣", "Space"],
  // `+` 在 aria-keyshortcuts 里是连接符。
  ["+", "Plus"],
]);

/** 已经画好的写法,按字符拆开、原样显示。 */
const PREDRAWN = /^[⌘⌃⌥⇧↵⌫⌦⇥↑↓←→]+[a-z0-9]?$/i;

/** 按 `+` 分段;末尾的 `+` 是主键本身(`mod++`)。 */
function segments(shortcut: string): string[] {
  let text = shortcut.trim();
  const plus = text.endsWith("+");
  if (plus) {
    text = text.slice(0, -1).trimEnd();
    if (text.endsWith("+")) text = text.slice(0, -1);
  }
  const parts: string[] = [];
  for (const raw of text.split("+")) {
    const part = raw.trim();
    if (part) parts.push(part);
  }
  if (plus) parts.push("+");
  return parts;
}

/**
 * 按字符拆键,不做平台换算(Button 的 `shortcut`):
 * `"⌘↵"` → `⌘` `↵`,`"Ctrl+K"` → `Ctrl` `K`。
 */
export function splitShortcut(shortcut: string): string[] {
  return shortcut.match(/[⌘⌃⌥⇧↵⌫⌦⇥↑↓←→⎋⏎␣]|[^⌘⌃⌥⇧↵⌫⌦⇥↑↓←→⎋⏎␣+\s]+|\+(?=\s*$)/g) ?? [];
}

/** `KbdGroup` 要画的键帽。 */
export function kbdGroupCaps(keys: KbdGroupOptions["keys"], mac: boolean): string[] {
  if (typeof keys !== "string") return keys.filter(Boolean);
  const caps: string[] = [];
  for (const segment of segments(keys)) {
    if (PREDRAWN.test(segment)) {
      caps.push(...segment);
      continue;
    }
    const lower = segment.toLowerCase();
    const name = MODIFIERS.get(lower) ?? KEY_ALIASES.get(lower) ?? lower;
    const label = CAP_LABELS.get(name);
    if (label) caps.push(label[mac ? 0 : 1]);
    else if (name.length === 1) caps.push(name.toUpperCase());
    else caps.push(name.charAt(0).toUpperCase() + name.slice(1));
  }
  return caps;
}

/**
 * 键帽的字符换成 `aria-keyshortcuts` 的写法:`"⌘↵"` → `Meta+Enter`。
 * 传屏幕上画出的键帽(`kbdGroupCaps` / `splitShortcut` 的结果),不要传 `mod+k` 这类写法。
 */
export function ariaKeyShortcuts(keys: string | readonly string[]): string {
  const caps = typeof keys === "string" ? splitShortcut(keys) : keys;
  let result = "";
  for (const cap of caps) {
    if (!cap) continue;
    const name = ARIA_NAMES.get(cap.toLowerCase()) ?? cap;
    result = result ? `${result}+${name}` : name;
  }
  return result;
}

let macPlatform: boolean | undefined;

/** 当前是否按 Mac 画键帽;在服务端返回 `fallback`。 */
export function isMacPlatform(fallback = true): boolean {
  // 不能看 `navigator`:Node 也有,而且 platform 是 "darwin"。
  if (typeof window === "undefined") return fallback;
  if (macPlatform === undefined) {
    const nav = navigator as Navigator & { userAgentData?: { platform?: string } };
    macPlatform = /mac|iphone|ipad|ipod/i.test(nav.userAgentData?.platform || nav.platform);
  }
  return macPlatform;
}

export interface ParsedShortcut {
  /** 匹配时 meta 或 ctrl 任一即可。 */
  mod: boolean;
  meta: boolean;
  ctrl: boolean;
  alt: boolean;
  shift: boolean;
  /** 小写的 `KeyboardEvent.key`。 */
  key: string;
}

export function parseShortcut(shortcut: string): ParsedShortcut | null {
  const parsed: ParsedShortcut = { mod: false, meta: false, ctrl: false, alt: false, shift: false, key: "" };
  for (const segment of segments(shortcut)) {
    const lower = segment.toLowerCase();
    const modifier = MODIFIERS.get(lower);
    if (modifier) parsed[modifier] = true;
    else parsed.key = KEY_ALIASES.get(lower) ?? lower;
  }
  return parsed.key ? parsed : null;
}

export function matchesShortcut(
  event: Pick<KeyboardEvent, "key" | "code" | "metaKey" | "ctrlKey" | "altKey" | "shiftKey">,
  parsed: ParsedShortcut,
): boolean {
  const { key } = parsed;
  if (
    event.key.toLowerCase() !== key &&
    // 物理键只在 `key` 靠不住时用:按了 ⌥,或非拉丁布局。否则 Dvorak/AZERTY 会按物理位置误判。
    !(
      /^[a-z0-9]$/.test(key) &&
      (event.altKey || !/^[a-z0-9]$/i.test(event.key)) &&
      event.code === (key >= "a" ? `Key${key.toUpperCase()}` : `Digit${key}`)
    )
  ) {
    return false;
  }
  if (parsed.mod) {
    if (!event.metaKey && !event.ctrlKey) return false;
  } else if (event.metaKey !== parsed.meta || event.ctrlKey !== parsed.ctrl) {
    return false;
  }
  // 大写字母和上档符号本身带 Shift,所以只在声明了 `shift` 时要求。
  return event.altKey === parsed.alt && (!parsed.shift || event.shiftKey);
}

export function keyboardShortcutBehavior(
  target: Window,
  initial: KeyboardShortcutOptions,
): Behavior<KeyboardShortcutOptions> {
  let options = initial;
  let source: string | null = null;
  let parsed: ParsedShortcut | null = null;

  function onKeyDown(event: KeyboardEvent): void {
    // Chrome 自动填充派发的 `keydown` 没有 `key`。
    if (!parsed || !event.key || event.defaultPrevented || (event.repeat && !options.repeat)) return;
    if (!matchesShortcut(event, parsed)) return;
    // 不带修饰键的键在输入框里是打字。
    if (!(parsed.mod || parsed.meta || parsed.ctrl || parsed.alt)) {
      const origin = event.composedPath()[0];
      if (origin instanceof HTMLElement && (origin.isContentEditable || origin.matches("input, textarea, select"))) return;
    }
    const focused = target.document.activeElement;
    const { scope } = options;
    if (scope !== undefined) {
      const element = typeof scope === "function" ? scope() : scope;
      if (!element?.contains(focused)) return;
    } else if (focused?.closest("[data-keyboard-scope]")) {
      return;
    }
    event.preventDefault();
    options.handler(event);
  }

  function apply(next: KeyboardShortcutOptions): void {
    options = next;
    const wanted = next.enabled === false ? null : next.shortcut;
    if (wanted === source) return;
    source = wanted;
    parsed = wanted ? parseShortcut(wanted) : null;
    // 同一个函数重复添加是空操作,换写法不会多订阅一份。
    if (parsed) target.addEventListener("keydown", onKeyDown);
    else target.removeEventListener("keydown", onKeyDown);
  }

  apply(initial);

  return {
    update: apply,
    destroy() {
      target.removeEventListener("keydown", onKeyDown);
    },
  };
}
