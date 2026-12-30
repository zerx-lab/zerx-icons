/**
 * ColorPicker 的框架无关部分。换算在 `color.ts`,弹层在 `popover.ts`,样式在
 * `styles/color-picker.css`,手感记录在 `components/color-picker/craft.md`。
 *
 * 框架保存 `ColorModel`(HSVA 唯一状态)、`format`、`formatOpen`、`open`。
 *
 * ```
 * <div {...colorPanelAttrs(...)} style={colorPanelStyle(color)}>
 *   <div {...colorSquareAttrs()}>                         ← colorSquareBehavior
 *     <span data-part="thumb" aria-hidden="true" />
 *     <span data-part="ghost" aria-hidden="true" />
 *   </div>
 *   <Slider data-part="hue" />  <Slider data-part="alpha" />   紧凑版,valuePosition="tooltip"
 *   <div data-part="row">
 *     DropdownMenu:触发器 <button {...colorFormatAttrs()}><span>HEX</span><svg/></button>,
 *       弹层 class `zx-color-format-menu`,四个带 checked 的 MenuItem
 *     [eyedropper: <button {...colorEyedropperAttrs()}><svg>glyphs.eyedropper</svg></button>]
 *   </div>
 *   <div data-part="fields" data-format={format}>
 *     hex: <label data-part="hex"><span aria-hidden="true">#</span>
 *            <input {...colorInputAttrs("Hex")} /></label>          ← colorHexBehavior
 *     逐个 colorChannels[format](TooltipGroup,300ms):
 *          <label data-part="channel"><input {...colorInputAttrs(label)} />   ← colorChannelBehavior
 *            [alpha: <span aria-hidden="true">%</span>]</label>
 *   </div>
 *   [swatches: <div data-part="swatches">                  ← colorSwatchesBehavior
 *      <div data-part="highlight" aria-hidden="true" />
 *      逐个 [label: Tooltip] <button {...colorSwatchCellAttrs(...)}>
 *        <span data-part="chip" style="--zx-swatch: <color>" /></button>]
 * </div>
 *
 * 触发器(弹层形态):
 *   普通  <button {...colorTriggerAttrs(...)}>[左标签] <ColorTile /> [<span data-part="hex">] [右标签]</button>
 *   可移除 <div {...colorFieldAttrs()}>                    ← colorFieldBehavior
 *            <div data-part="highlight" aria-hidden="true" />
 *            上面的 button(带 data-zx-item),<button {...colorRemoveAttrs()}><svg>glyphs.close</svg></button>
 *          </div>
 * ```
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import * as highlight from "../primitives/highlight";
import * as press from "../primitives/press";
import {
  channelText,
  formatColor,
  formatHex,
  limitChannel,
  normalizeColor,
  parseColor,
  parsedColor,
  parseHsva,
  rgb255,
  toHsva,
  type ChannelSpec,
  type ColorFormat,
  type ColorState,
  type HSVA,
  type ParsedColor,
} from "./color";

export type ColorSwatchItem = string | { color: string; label?: string };

/* ── 状态 ── */

export interface ColorModel extends ColorState {
  /** 已经看过的受控值。 */
  seen: string | undefined;
  /** 面板自己刚发出的字符串。 */
  emitted: string | undefined;
}

export function createColorModel(value: string | undefined): ColorModel {
  return { color: parseHsva(value) ?? (parseHsva("#FF0000") as HSVA), okHue: undefined, seen: value, emitted: undefined };
}

/**
 * 受控值变了才同步。自己发出的字符串回传时不重新解析(取整会让拇指跳动、色相丢失),
 * 解析不了的值忽略。没有变化返回原对象。
 */
export function syncColorModel(model: ColorModel, value: string | undefined): ColorModel {
  if (value === undefined || value === model.seen) return model;
  if (value === model.emitted) return { ...model, seen: value };
  const color = parseHsva(value, model.color.h);
  return color ? { color, okHue: undefined, seen: value, emitted: undefined } : { ...model, seen: value };
}

export interface ColorChange {
  model: ColorModel;
  value: string;
  parsed: ParsedColor;
}

export function changeColor(model: ColorModel, next: ColorState, format: ColorFormat): ColorChange {
  const value = formatColor(next.color, format, next.okHue);
  return { model: { ...next, seen: model.seen, emitted: value }, value, parsed: parsedColor(next.color, next.okHue) };
}

let context: CanvasRenderingContext2D | null | undefined;

/** 色板与屏幕取色接受任意 CSS 颜色(含命名色):命名色借浏览器换成 hex。 */
export function resolveCssColor(input: string): string | null {
  if (parseColor(input)) return input;
  if (typeof document === "undefined") return null;
  context ??= document.createElement("canvas").getContext("2d");
  if (!context) return null;
  // 无效值会保留原值:两个不同的底色得到相同结果才说明它被接受。
  context.fillStyle = "#000000";
  context.fillStyle = input;
  const first = context.fillStyle;
  context.fillStyle = "#ffffff";
  context.fillStyle = input;
  return context.fillStyle === first ? (first as string) : null;
}

export function pickColor(model: ColorModel, input: string): ColorState | null {
  const resolved = resolveCssColor(input);
  const color = resolved ? parseColor(resolved) : null;
  // 灰阶的 `hsl()` 色板自带色相 0,不能盖掉当前色相。
  return color && { color: toHsva({ ...color, hue: undefined }, model.color.h), okHue: undefined };
}

export function swatchOf(item: ColorSwatchItem): { color: string; label: string | undefined } {
  return typeof item === "string" ? { color: item, label: undefined } : { color: item.color, label: item.label };
}

export function swatchSelected(color: HSVA, swatch: string): boolean {
  const resolved = resolveCssColor(swatch);
  return !!resolved && normalizeColor(resolved) === formatHex(color, true);
}

/** 触发器上的 6 位大写 hex;解析不了时原样显示。 */
export function triggerText(value: string | undefined, color: HSVA): string {
  return value !== undefined && !parseColor(value) ? value : formatHex(color, false).slice(1).toUpperCase();
}

export function hexText(color: HSVA): string {
  return formatHex(color).slice(1).toUpperCase();
}

export function eyedropperSupported(): boolean {
  return typeof window !== "undefined" && "EyeDropper" in window;
}

/** 用户取消时返回 `null`。 */
export async function pickScreenColor(): Promise<string | null> {
  const Dropper = (window as unknown as { EyeDropper: new () => { open(): Promise<{ sRGBHex: string }> } }).EyeDropper;
  try {
    return (await new Dropper().open()).sRGBHex;
  } catch {
    return null;
  }
}

/* ── 属性 ── */

export function colorPanelAttrs({
  size,
  substrate = 1,
  popover,
}: {
  size?: "default" | "compact" | undefined;
  substrate?: number | undefined;
  popover?: boolean | undefined;
} = {}): Attrs {
  return {
    class: "zx-color-picker",
    "data-zx-size": size,
    "data-surface": popover ? undefined : String(Math.max(substrate, 3)),
    "data-popover": flag(popover),
  };
}

/** 面板上供方块、滑轨和拇指取色的变量。 */
export function colorPanelStyle(color: HSVA): Record<string, string> {
  const { r, g, b } = rgb255(color);
  return {
    "--zx-color-hue": String(color.h),
    "--zx-color-s": String(color.s),
    "--zx-color-v": String(color.v),
    "--zx-color-rgb": `${r} ${g} ${b}`,
  };
}

export function colorSquareAttrs(): Attrs {
  return { "data-part": "square", role: "application", tabindex: 0, "aria-label": "Saturation and brightness" };
}

export function colorFormatAttrs(): Attrs {
  return { "data-part": "format", "aria-label": "Color format" };
}

export function colorEyedropperAttrs(): Attrs {
  return { "data-part": "eyedropper", "aria-label": "Pick color from screen" };
}

export function colorInputAttrs(label: string): Attrs {
  return { "data-part": "input", "aria-label": label };
}

export function colorSwatchCellAttrs(color: string, label: string | undefined, selected: boolean): Attrs {
  return {
    "data-part": "swatch",
    "data-zx-item": "",
    "data-color": color,
    "data-active": flag(selected),
    "aria-label": label ?? `Select color ${color}`,
    "aria-pressed": String(selected),
  };
}

export function colorTriggerAttrs({ open, size }: { open: boolean; size?: "default" | "compact" | undefined }): Attrs {
  return {
    class: "zx-color-trigger",
    "data-part": "trigger",
    "data-zx-item": "",
    "data-zx-size": size,
    "data-open": flag(open),
    "aria-haspopup": "dialog",
    "aria-expanded": String(open),
  };
}

export function colorFieldAttrs({ size }: { size?: "default" | "compact" | undefined } = {}): Attrs {
  return { class: "zx-color-field", "data-zx-size": size };
}

export function colorRemoveAttrs(): Attrs {
  return { "data-part": "remove", "data-zx-item": "", "aria-label": "Remove color" };
}

/* ── 行为 ── */

export interface ColorSquareOptions {
  s: number;
  v: number;
  onChange: (next: { s: number; v: number }) => void;
}

const unit = (value: number) => Math.min(1, Math.max(0, value));

export function colorSquareBehavior(square: HTMLElement, initial: ColorSquareOptions): Behavior<ColorSquareOptions> {
  let options = initial;
  let dragging: number | null = null;
  const events = new AbortController();
  const listen = { signal: events.signal };
  const ghost = square.querySelector<HTMLElement>(':scope > [data-part="ghost"]');

  function at(event: PointerEvent): { x: number; y: number } {
    const box = square.getBoundingClientRect();
    return { x: unit((event.clientX - box.left) / box.width), y: unit((event.clientY - box.top) / box.height) };
  }
  function hideGhost(): void {
    ghost?.removeAttribute("data-shown");
  }
  function release(event: PointerEvent): void {
    if (event.pointerId === dragging) dragging = null;
  }

  square.addEventListener(
    "pointerdown",
    (event) => {
      if (event.button !== 0) return;
      event.preventDefault();
      dragging = event.pointerId;
      square.setPointerCapture(event.pointerId);
      square.focus({ preventScroll: true, focusVisible: false } as FocusOptions);
      hideGhost();
      const { x, y } = at(event);
      options.onChange({ s: x, v: 1 - y });
    },
    listen,
  );
  square.addEventListener(
    "pointermove",
    (event) => {
      const { x, y } = at(event);
      if (dragging === event.pointerId) {
        options.onChange({ s: x, v: 1 - y });
      } else if (ghost && event.pointerType !== "touch") {
        ghost.style.left = `${x * 100}%`;
        ghost.style.top = `${y * 100}%`;
        ghost.setAttribute("data-shown", "");
      }
    },
    listen,
  );
  square.addEventListener("pointerup", release, listen);
  square.addEventListener("pointercancel", release, listen);
  square.addEventListener("pointerleave", hideGhost, listen);
  square.addEventListener(
    "keydown",
    (event) => {
      const step = event.shiftKey ? 0.1 : 0.01;
      let { s, v } = options;
      if (event.key === "ArrowLeft") s -= step;
      else if (event.key === "ArrowRight") s += step;
      else if (event.key === "ArrowUp") v += step;
      else if (event.key === "ArrowDown") v -= step;
      else return;
      event.preventDefault();
      options.onChange({ s: unit(s), v: unit(v) });
    },
    listen,
  );

  return {
    update(next) {
      options = next;
    },
    destroy: () => events.abort(),
  };
}

export interface ColorChannelOptions {
  spec: ChannelSpec;
  value: number;
  onCommit: (value: number) => void;
}

/** 开始横向拖动改数的距离(px)。 */
const SCRUB_START = 2;

/** 数值框:静止时按住横向拖改数,不拖就松开进入编辑;键盘聚焦直接编辑。 */
export function colorChannelBehavior(input: HTMLInputElement, initial: ColorChannelOptions): Behavior<ColorChannelOptions> {
  let options = initial;
  let dirty = false;
  let scrub: AbortController | null = null;
  const events = new AbortController();
  const listen = { signal: events.signal };

  const text = (value: number, spec: ChannelSpec) => channelText(value, spec) + (spec.channel === "a" ? "%" : "");
  const show = () => {
    dirty = false;
    input.value = text(options.value, options.spec);
  };
  function commit(): void {
    if (!dirty) return;
    dirty = false;
    const number = parseFloat(input.value.replace("%", ""));
    if (!Number.isNaN(number)) options.onCommit(limitChannel(number, options.spec));
    show();
  }
  function apply(value: number): void {
    dirty = false;
    const next = limitChannel(value, options.spec);
    input.value = text(next, options.spec);
    options.onCommit(next);
  }

  input.addEventListener(
    "pointerdown",
    (event) => {
      // 已经在编辑:让浏览器定位插入点。
      if (event.button !== 0 || document.activeElement === input) return;
      event.preventDefault();
      scrub = new AbortController();
      const { signal } = scrub;
      const start = { value: options.value, x: event.clientX };
      let total = 0;
      // 按帧累加,中途按下或松开 Shift 只改之后的步长。
      let carry = 0;
      let raw = start.value;
      let cursor: HTMLElement | null = null;
      let x = event.clientX;
      const y = event.clientY;
      let last = event.clientX;
      const finish = () => {
        scrub?.abort();
        scrub = null;
        if (document.pointerLockElement === input) document.exitPointerLock();
        const scrubbed = cursor !== null;
        cursor?.remove();
        input.removeAttribute("data-scrubbing");
        if (scrubbed) input.blur();
        else {
          input.focus({ preventScroll: true });
          input.select();
        }
      };
      document.addEventListener(
        "pointermove",
        (move) => {
          const locked = document.pointerLockElement === input;
          const delta = locked ? move.movementX : move.clientX - last;
          last = move.clientX;
          total += delta;
          if (!cursor) {
            if (Math.abs(total) < SCRUB_START) return;
            input.setAttribute("data-scrubbing", "");
            cursor = document.createElement("div");
            cursor.className = "zx-color-cursor";
            cursor.setAttribute("aria-hidden", "true");
            document.body.append(cursor);
            // 不支持或被拒绝时照样用客户区坐标拖动。
            void Promise.resolve(input.requestPointerLock?.()).catch(() => {});
          }
          x = (x + delta + window.innerWidth) % window.innerWidth;
          cursor.style.translate = `${x}px ${y}px`;
          carry += delta;
          const pixels = Math.trunc(carry);
          carry -= pixels;
          const { spec } = options;
          raw += pixels * (move.shiftKey ? spec.big : spec.step);
          if (!spec.wrap) raw = Math.min(spec.max, Math.max(spec.min, raw));
          apply(raw);
        },
        { signal },
      );
      document.addEventListener("pointerup", finish, { signal });
      document.addEventListener("pointercancel", finish, { signal });
    },
    listen,
  );
  input.addEventListener("focus", () => input.select(), listen);
  input.addEventListener("input", () => (dirty = true), listen);
  input.addEventListener("blur", commit, listen);
  input.addEventListener(
    "keydown",
    (event) => {
      const { spec } = options;
      const step = event.shiftKey ? spec.big : spec.step;
      if (event.key === "ArrowUp" || event.key === "ArrowDown") {
        event.preventDefault();
        const current = dirty ? parseFloat(input.value) : options.value;
        apply((Number.isNaN(current) ? options.value : current) + (event.key === "ArrowUp" ? step : -step));
        input.select();
      } else if ((event.key === "Home" || event.key === "End") && !spec.wrap) {
        event.preventDefault();
        apply(event.key === "Home" ? spec.min : spec.max);
      } else if (event.key === "Enter") {
        event.preventDefault();
        commit();
        input.select();
      } else if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        show();
        input.blur();
      }
    },
    listen,
  );
  show();

  return {
    update(next) {
      options = next;
      if (!dirty) input.value = text(next.value, next.spec);
    },
    destroy() {
      scrub?.abort();
      events.abort();
    },
  };
}

export interface ColorHexOptions {
  /** 当前颜色的 6 或 8 位大写 hex(无 `#`)。 */
  text: string;
  onCommit: (hex: string) => void;
}

const HEX_INPUT = /^#?([0-9a-f]{3,4}|[0-9a-f]{6}|[0-9a-f]{8})$/i;

export function colorHexBehavior(input: HTMLInputElement, initial: ColorHexOptions): Behavior<ColorHexOptions> {
  let options = initial;
  let dirty = false;
  const events = new AbortController();
  const listen = { signal: events.signal };
  const show = () => {
    dirty = false;
    input.value = options.text;
  };
  function commit(): void {
    if (!dirty) return;
    dirty = false;
    const hex = HEX_INPUT.exec(input.value.trim())?.[1];
    if (hex) options.onCommit(`#${hex}`);
    show();
  }
  input.addEventListener("input", () => (dirty = true), listen);
  input.addEventListener("blur", commit, listen);
  input.addEventListener(
    "keydown",
    (event) => {
      if (event.key === "Enter") {
        event.preventDefault();
        commit();
        input.select();
      } else if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        show();
        input.blur();
      }
    },
    listen,
  );
  show();
  return {
    update(next) {
      options = next;
      // 聚焦时外部改值不覆盖草稿。
      if (!dirty) input.value = next.text;
    },
    destroy: () => events.abort(),
  };
}

export interface ColorSwatchesOptions {
  onPick: (color: string) => void;
}

export function colorSwatchesBehavior(grid: HTMLElement, initial: ColorSwatchesOptions): Behavior<ColorSwatchesOptions> {
  let options = initial;
  const hover = highlight.behavior(grid, { axis: "xy", gapClick: false, isSelected: () => false });
  const pressing = press.behavior(grid, { selector: "[data-part='swatch']" });
  const events = new AbortController();
  grid.addEventListener(
    "click",
    (event) => {
      const color = (event.target as Element).closest<HTMLElement>("[data-part='swatch']")?.dataset.color;
      if (color !== undefined) options.onPick(color);
    },
    { signal: events.signal },
  );
  return {
    update(next) {
      options = next;
    },
    destroy() {
      events.abort();
      hover.destroy();
      pressing.destroy();
    },
  };
}

/** 可移除型触发器:两段共用一个横向高亮,缝隙点击不代触发。 */
export function colorFieldBehavior(field: HTMLElement): Behavior<Record<never, never>> {
  const hover = highlight.behavior(field, { axis: "x", gapClick: false, isSelected: () => false });
  return { update() {}, destroy: () => hover.destroy() };
}

export { colorChannels, channelValue, defaultColor, normalizeColor, setChannel } from "./color";
export type { ChannelSpec, ColorFormat, ColorState, HSVA, ParsedColor } from "./color";
