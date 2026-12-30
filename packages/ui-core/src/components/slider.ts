/**
 * Slider 的框架无关部分。样式在 `styles/slider.css`,手感记录在 `components/slider/craft.md`。
 *
 * 两套设计:`compact`(轨道加圆滑块)与 `row`(带边框的一行,`pips` 或 `scrubber`)。
 * `sliderDesign(props, outerSize)` 决定用哪套;`outerSize` 由框架持有(初值 `"default"`),
 * 行为用 `onSizeChange` 报告外层的 `data-zx-size`。根元素要按设计区分 key:换设计即换一套子节点,
 * 行为随之重建。
 *
 * `values` 一律是数组(单值一个、范围两个)。标记(各框架必须一致),`[...]` 是条件部件:
 *
 * ```
 * compact
 * <div {...sliderAttrs(options)} style="--zx-slider-*">          ← sliderBehavior
 *   [valuePosition 为 left / top 时的数值]
 *   <div data-part="area">
 *     <div data-part="hit">
 *       <span data-part="track"><span data-part="fill" /><span data-part="preview" /></span>
 *       [showSteps:<span data-part="dots">每个步值 <span data-part="dot" style="--zx-slider-p: 0..1" /></span>]
 *       每个值一个 <span {...sliderThumbAttrs(...)}><span data-part="knob" /></span>
 *     </div>
 *     [showValue:气泡,tooltip 模式每个值一个,否则一个]
 *   </div>
 *   [valuePosition 为 right / bottom 时的数值]
 * </div>
 *
 * 数值(showValue 且 valuePosition 不是 tooltip)
 * <div data-part="value" data-zx-size="default">
 *   <span data-part="sizer" aria-hidden="true">[label: ]{format(min)}[ – format(min)]</span>
 *   <span data-part="sizer" aria-hidden="true">同上,用 max</span>
 *   <span data-part="text">
 *     [<span data-part="prefix">{label}: </span>]
 *     每个值:[第二个之前 <span data-part="separator">–</span>]
 *       <span data-part="number" data-index>{format(v)}</span>
 *       <input {...sliderEditorAttrs(index, range)} />            非受控,框架不绑 value 与事件
 *   </span>
 * </div>
 *
 * 气泡
 * <div {...sliderBubbleAttrs()}><span data-part="bubble-text" /><span data-part="bubble-previous" /></div>
 * 两个 span 永远不渲染子节点,文字由行为写。
 *
 * row
 * <div {...sliderAttrs(options)}>                                ← sliderBehavior
 *   <div data-part="hit">
 *     <div data-part="row">
 *       [pips:<span data-part="dots">每个步值 <span data-part="dot" style="--zx-slider-p" [data-current] /></span>
 *        <span data-part="mask" aria-hidden="true">
 *          <span data-part="mask-label">{label}</span>
 *          <span data-part="mask-value" style="min-inline-size: Nch">{format(v)}</span>
 *        </span>]
 *       <span data-part="fill" /><span data-part="preview" /><span data-part="line" />
 *       <span data-part="label">{label}</span>
 *       <span data-part="number" style="min-inline-size: Nch">{format(v)}</span>
 *       [scrubber:<span data-part="grip" />]
 *     </div>
 *   </div>
 *   气泡(一个)
 *   <span {...sliderThumbAttrs(...)} />                           视觉隐藏,只供键盘与读屏
 * </div>
 * ```
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { animate, current, forget, frame, isAnimating, stop, type Transition } from "../motion";

export type SliderValue = number | [number, number];
export type SliderSize = "default" | "compact";
export type SliderVariant = "pips" | "scrubber";
export type SliderValuePosition = "left" | "right" | "top" | "bottom" | "tooltip";
export type SliderDesign = "compact" | "row";

export interface SliderDesignOptions {
  value?: SliderValue | undefined;
  defaultValue?: SliderValue | undefined;
  size?: SliderSize | undefined;
  steps?: readonly number[] | undefined;
  showSteps?: boolean | undefined;
  showValue?: boolean | undefined;
  valuePosition?: SliderValuePosition | undefined;
  trackBackground?: string | undefined;
  fillBackground?: string | undefined;
  hideFill?: boolean | undefined;
  thumbColor?: string | undefined;
  thumbBorderColor?: string | undefined;
}

/** 范围值、任一紧凑版专属属性(传没传,不看真假)或尺寸为 compact 时走紧凑版。 */
export function sliderDesign(options: SliderDesignOptions, outerSize: SliderSize = "default"): SliderDesign {
  const compactOnly = [
    options.steps,
    options.showSteps,
    options.showValue,
    options.valuePosition,
    options.trackBackground,
    options.fillBackground,
    options.hideFill,
    options.thumbColor,
    options.thumbBorderColor,
  ];
  return Array.isArray(options.value ?? options.defaultValue) ||
    compactOnly.some((prop) => prop !== undefined) ||
    (options.size ?? outerSize) === "compact"
    ? "compact"
    : "row";
}

export interface SliderScaleOptions {
  min?: number | undefined;
  max?: number | undefined;
  step?: number | undefined;
  steps?: readonly number[] | undefined;
}

export interface SliderScale {
  min: number;
  max: number;
  step: number;
  /** `steps` 给了两个以上的值时。 */
  steps: readonly number[] | null;
  percent(value: number): number;
  snap(raw: number): number;
  /** 所有可取的步值。 */
  stops(): number[];
}

export function sliderScale({ min = 0, max = 100, step = 1, steps }: SliderScaleOptions = {}): SliderScale {
  const list = steps ? [...new Set(steps)].sort((a, b) => a - b) : null;
  const custom = list && list.length >= 2 ? list : null;
  const low = custom?.[0] ?? min;
  const high = custom?.[custom.length - 1] ?? max;
  const decimals = String(step).split(".")[1]?.length ?? 0;
  const snap = (raw: number): number => {
    if (custom) {
      // 正中间时取较小的。
      return custom.reduce((best, item) => (Math.abs(item - raw) < Math.abs(best - raw) ? item : best), low);
    }
    const stepped = step > 0 ? Math.round((raw - low) / step) * step + low : raw;
    return Number(Math.min(high, Math.max(low, stepped)).toFixed(decimals));
  };
  return {
    min: low,
    max: high,
    step,
    steps: custom,
    percent: (value) => (high === low ? 0 : Math.min(1, Math.max(0, (value - low) / (high - low)))),
    snap,
    stops: () =>
      custom
        ? [...custom]
        : Array.from({ length: step > 0 ? Math.round((high - low) / step) + 1 : 2 }, (_, index) => snap(low + index * step)),
  };
}

/** 行式版数值的最小宽度(`ch`):两端格式化结果里较长的那个。 */
export function sliderValueWidth(scale: SliderScale, format: (value: number) => string): number {
  return Math.max(format(scale.min).length, format(scale.max).length);
}

export function sliderAttrs({
  design,
  variant = "pips",
  values,
  valuePosition = "left",
  disabled,
  size,
  thumbBorder,
}: {
  design: SliderDesign;
  variant?: SliderVariant | undefined;
  values: readonly number[];
  valuePosition?: SliderValuePosition | undefined;
  disabled?: boolean | undefined;
  size?: SliderSize | undefined;
  thumbBorder?: boolean | undefined;
}): Attrs {
  return {
    class: "zx-slider",
    "data-design": design,
    "data-variant": design === "row" ? variant : undefined,
    "data-value-position": design === "compact" ? valuePosition : undefined,
    "data-range": flag(values.length > 1),
    "data-disabled": flag(disabled),
    "data-thumb-border": flag(thumbBorder),
    "data-zx-size": size,
  };
}

export function sliderThumbAttrs({
  index,
  values,
  scale,
  label,
  disabled,
  formatValue,
}: {
  index: number;
  values: readonly number[];
  scale: SliderScale;
  label?: string | undefined;
  disabled?: boolean | undefined;
  formatValue?: ((value: number) => string) | undefined;
}): Attrs {
  const end = index === 0 ? "minimum" : "maximum";
  const value = values[index] ?? scale.min;
  return {
    role: "slider",
    tabindex: disabled ? -1 : 0,
    "data-part": "thumb",
    "data-index": String(index),
    "aria-label": values.length > 1 ? (label ? `${label} ${end}` : end === "minimum" ? "Minimum" : "Maximum") : label,
    "aria-valuemin": String(scale.min),
    "aria-valuemax": String(scale.max),
    "aria-valuenow": String(value),
    "aria-valuetext": formatValue?.(value),
    "aria-orientation": "horizontal",
    "aria-disabled": disabled ? "true" : undefined,
  };
}

export function sliderEditorAttrs(index: number, range: boolean): Attrs & { inputmode: "decimal" } {
  return {
    "data-part": "editor",
    "data-index": String(index),
    "aria-label": range ? `Edit slider value (${index === 0 ? "start" : "end"})` : "Edit slider value",
    inputmode: "decimal",
  };
}

export function sliderBubbleAttrs(): Attrs {
  return { "data-part": "bubble", "data-zx-size": "default", "aria-hidden": "true" };
}

export interface SliderBehaviorOptions extends SliderScaleOptions {
  design: SliderDesign;
  values: readonly number[];
  onValueChange: (values: number[]) => void;
  disabled?: boolean | undefined;
  variant?: SliderVariant | undefined;
  showValue?: boolean | undefined;
  valuePosition?: SliderValuePosition | undefined;
  formatValue?: ((value: number) => string) | undefined;
  /** 外层尺寸设置(不含组件自己的)。 */
  onSizeChange?: ((size: SliderSize) => void) | undefined;
}

/** 轨道两端各外扩的命中区由样式画;滑块占位盒宽 20。 */
const THUMB = 20;
/** 气泡延迟出现与步进气泡的停留时间(ms)。 */
const BUBBLE_DELAY = 100;
const BUBBLE_LINGER = 150;
/** 步距达到它时每步一个气泡,之间滑动。 */
const GLIDE_GAP = 16;
/** 步进气泡与锚点的距离。 */
const BUBBLE_OFFSET = 8;

const formatter = (options: SliderBehaviorOptions) => options.formatValue ?? String;

interface Channel {
  to(value: number, transition: Transition): void;
  get(): number;
  moving(): boolean;
  stop(): void;
}

/** 一个跟着弹簧走的数值:借一个游离节点用同一个动画引擎。 */
function channel(): Channel {
  const node = document.createElement("div");
  return {
    to(value, transition) {
      animate(node, { x: value }, transition);
    },
    get: () => current(node, "x") ?? 0,
    moving: () => isAnimating(node),
    stop: () => stop(node),
  };
}

/** 动画进行中逐帧重画派生的样式。 */
function follower(channels: { moving(): boolean }[], render: () => void) {
  let cancel: (() => void) | null = null;
  function kick(): void {
    render();
    if (channels.some((item) => item.moving())) {
      cancel ??= frame(() => {
        cancel = null;
        kick();
      });
    }
  }
  return { kick, destroy: () => cancel?.() };
}

interface Bubble {
  readonly shown: boolean;
  /** `glide` 时横向滑到新锚点,宽度随文字变化,新旧文字交叠。 */
  show(content: string, x: number, top: number | ((height: number) => number), glide?: boolean): void;
  hide(): void;
  destroy(): void;
}

function createBubble(element: HTMLElement | undefined): Bubble {
  const text = element?.querySelector<HTMLElement>(':scope > [data-part="bubble-text"]');
  const previous = element?.querySelector<HTMLElement>(':scope > [data-part="bubble-previous"]');
  let shown = false;

  function release(): void {
    if (!element) return;
    forget(element, "width");
    element.style.width = "";
  }

  return {
    get shown() {
      return shown;
    },
    show(content, x, top, glide = false) {
      if (!element || !text || !previous) return;
      const was = text.textContent;
      if (!shown) {
        release();
        text.textContent = content;
        animate(element, { x }, "instant");
        shown = true;
        // 退场途中重新出现时从当前状态继续。
        const gone = !current(element, "opacity");
        animate(element, { opacity: 1, y: 0 }, "fast", gone ? { from: { opacity: 0, y: 4 } } : undefined);
      } else {
        if (was !== content) {
          if (glide) {
            const width = element.offsetWidth;
            release();
            previous.textContent = was;
            text.textContent = content;
            animate(previous, { opacity: 0 }, { exit: "fast" }, { from: { opacity: 1 } });
            animate(text, { opacity: 1 }, "fast", { from: { opacity: 0 } });
            animate(element, { width: element.offsetWidth }, "fast", { from: { width }, onComplete: release });
          } else {
            text.textContent = content;
          }
        }
        animate(element, { x }, glide ? "fast" : "instant");
      }
      element.style.top = `${typeof top === "number" ? top : top(element.offsetHeight)}px`;
    },
    hide() {
      if (!element || !shown) return;
      shown = false;
      animate(element, { opacity: 0, y: 4 }, { exit: "fast" });
    },
    destroy() {
      if (element) stop(element);
    },
  };
}

/** 步进气泡默认在锚点上方,放不下时翻到下方。 */
function besideAnchor(container: HTMLElement, anchorTop: number, anchorBottom: number) {
  return (height: number) => {
    const above = anchorTop - BUBBLE_OFFSET - height;
    return container.getBoundingClientRect().top + above >= 0 ? above : anchorBottom + BUBBLE_OFFSET;
  };
}

/** 视口横坐标换成 `element` 里从起始边量起的布局像素。 */
function localX(element: HTMLElement, clientX: number, rtl: boolean): number {
  const box = element.getBoundingClientRect();
  const x = (clientX - box.left) / (box.width / element.offsetWidth || 1) - element.clientLeft;
  return rtl ? element.clientWidth - x : x;
}

/** 按下时阻止了默认的焦点移动,组件内的焦点(比如数值输入框)在这里手动放掉。 */
function blurWithin(root: HTMLElement): void {
  const focused = document.activeElement;
  if (focused instanceof HTMLElement && root.contains(focused)) focused.blur();
}

/** 键盘、点数值编辑、外层尺寸:两套设计相同。 */
function shared(root: HTMLElement, options: () => SliderBehaviorOptions, signal: AbortSignal): () => void {
  function commit(index: number, next: number): void {
    const { values } = options();
    // 范围值不能越过另一个。
    const other = values[1 - index];
    if (other !== undefined) next = index === 0 ? Math.min(next, other) : Math.max(next, other);
    if (next === values[index]) return;
    const result = [...values];
    result[index] = next;
    options().onValueChange(result);
  }

  root.addEventListener(
    "keydown",
    (event) => {
      const target = event.target as HTMLElement;
      if (target.dataset.part !== "thumb" || options().disabled || event.ctrlKey || event.metaKey || event.altKey) return;
      const index = Number(target.dataset.index);
      const value = options().values[index];
      if (value === undefined) return;
      const scale = sliderScale(options());
      const rtl = getComputedStyle(root).direction === "rtl";
      let direction = 0;
      let big = event.shiftKey;
      if (event.key === "ArrowUp" || event.key === (rtl ? "ArrowLeft" : "ArrowRight")) direction = 1;
      else if (event.key === "ArrowDown" || event.key === (rtl ? "ArrowRight" : "ArrowLeft")) direction = -1;
      else if (event.key === "PageUp" || event.key === "PageDown") {
        direction = event.key === "PageUp" ? 1 : -1;
        big = true;
      } else if (event.key !== "Home" && event.key !== "End") return;
      event.preventDefault();
      let next: number;
      if (event.key === "Home") next = scale.min;
      else if (event.key === "End") next = scale.max;
      else if (scale.steps) {
        // 自定义步值按序号走。
        const at = scale.steps.indexOf(scale.snap(value));
        const to = Math.min(scale.steps.length - 1, Math.max(0, at + direction * (big ? 10 : 1)));
        next = scale.steps[to] ?? value;
      } else {
        next = scale.snap(value + direction * (big ? 10 : scale.step));
      }
      commit(index, next);
    },
    { signal },
  );

  /* 点数值原地换成输入框;显示哪个由根上的 `data-editing` 决定。 */
  function finish(input: HTMLInputElement, save: boolean): void {
    if (root.getAttribute("data-editing") !== input.dataset.index) return;
    root.removeAttribute("data-editing");
    const text = input.value.trim();
    const typed = Number(text);
    if (!save || text === "" || !Number.isFinite(typed)) return;
    const scale = sliderScale(options());
    commit(Number(input.dataset.index), scale.snap(Math.min(scale.max, Math.max(scale.min, typed))));
  }

  const editorOf = (event: Event): HTMLInputElement | null => {
    const target = event.target;
    return target instanceof HTMLInputElement && target.dataset.part === "editor" ? target : null;
  };

  root.addEventListener(
    "click",
    (event) => {
      const number = (event.target as Element).closest<HTMLElement>('[data-part="value"] [data-part="number"]');
      const index = number?.dataset.index;
      if (index === undefined || options().disabled) return;
      const input = root.querySelector<HTMLInputElement>(`[data-part="editor"][data-index="${index}"]`);
      if (!input) return;
      input.value = String(options().values[Number(index)]);
      root.setAttribute("data-editing", index);
      input.focus();
      frame(() => input.select());
    },
    { signal },
  );
  root.addEventListener(
    "keydown",
    (event) => {
      const input = editorOf(event);
      if (!input || (event.key !== "Enter" && event.key !== "Escape") || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      finish(input, event.key === "Enter");
    },
    { signal },
  );
  root.addEventListener(
    "focusout",
    (event) => {
      const input = editorOf(event);
      if (input) finish(input, true);
    },
    { signal },
  );

  // 外层尺寸设置决定用哪套设计,它可能在运行时改变。
  const read = () => {
    const size = root.parentElement?.closest("[data-zx-size]")?.getAttribute("data-zx-size");
    options().onSizeChange?.(size === "compact" ? "compact" : "default");
  };
  const sizes = new MutationObserver(read);
  for (let node = root.parentElement; node; node = node.parentElement) {
    sizes.observe(node, { attributes: true, attributeFilter: ["data-zx-size"] });
  }
  read();
  return () => sizes.disconnect();
}

interface Drag {
  pointer: number;
  index: number;
  /** 从第一下起就直接赋值(scrubber 的抓取条)。 */
  direct: boolean;
}

function compactBehavior(root: HTMLElement, initial: SliderBehaviorOptions): Behavior<SliderBehaviorOptions> {
  let options = initial;
  const events = new AbortController();
  const listen = { signal: events.signal };
  const area = root.querySelector<HTMLElement>(':scope > [data-part="area"]') as HTMLElement;
  const hit = area.querySelector<HTMLElement>(':scope > [data-part="hit"]') as HTMLElement;
  let drag: Drag | null = null;
  let hovered = false;
  /** 轨道布局宽;0 表示还没量到。 */
  let width = 0;
  /** 拖动中的值;其余时候跟 `options.values`。 */
  let latest: number[] = [];
  const thumbs = [channel(), channel()];
  /** 各滑块正在去的位置。 */
  const targets: number[] = [];
  let timer: number | undefined;
  /** 悬停气泡等待期间的最新内容。 */
  let pending: (() => void) | null = null;
  let linger: number | undefined;
  /** 悬停气泡是步进气泡:离开后停留一会儿。 */
  let gliding = false;
  const bubbles = new Map<HTMLElement, Bubble>();

  const rtl = () => getComputedStyle(root).direction === "rtl";
  const values = () => (drag ? latest : options.values);
  const toPixel = (value: number) => sliderScale(options).percent(value) * Math.max(0, width - THUMB);
  const toValue = (pixel: number) => {
    const scale = sliderScale(options);
    return scale.snap(scale.min + (width > THUMB ? pixel / (width - THUMB) : 0) * (scale.max - scale.min));
  };
  const clampPixel = (x: number) => Math.min(Math.max(x - THUMB / 2, 0), Math.max(0, width - THUMB));

  function bubbleAt(index: number) {
    const element = area.querySelectorAll<HTMLElement>(':scope > [data-part="bubble"]')[index];
    if (!element) return null;
    let bubble = bubbles.get(element);
    if (!bubble) bubbles.set(element, (bubble = createBubble(element)));
    return bubble;
  }

  function render(): void {
    if (!width) return;
    const right = rtl();
    const count = values().length;
    const x = thumbs.slice(0, count).map((thumb) => thumb.get());
    hit.querySelectorAll<HTMLElement>(':scope > [data-part="thumb"]').forEach((thumb, index) => {
      thumb.style.translate = `${right ? -(x[index] ?? 0) : (x[index] ?? 0)}px`;
    });
    const [low = 0, high] = x;
    const fill = hit.querySelector<HTMLElement>('[data-part="fill"]');
    if (fill) {
      fill.style.insetInlineStart = `${high === undefined ? 0 : low + 9}px`;
      fill.style.inlineSize = `${Math.max(0, high === undefined ? low + 9 : high - low)}px`;
    }
    const dots = hit.querySelector<HTMLElement>(':scope > [data-part="dots"]');
    if (dots) {
      // 填充侧的步点藏掉,边缘 2px 羽化,跟着滑块走。
      const to = right ? "to left" : "to right";
      const from = low + THUMB / 2;
      const end = (high ?? 0) + THUMB / 2;
      dots.style.maskImage =
        high === undefined
          ? `linear-gradient(${to}, transparent ${from}px, #000 ${from + 2}px)`
          : `linear-gradient(${to}, #000 ${from - 2}px, transparent ${from}px, transparent ${end}px, #000 ${end + 2}px)`;
    }
    if (options.valuePosition === "tooltip" && options.showValue !== false) {
      const visible = hovered || drag !== null;
      x.forEach((position, index) => {
        const bubble = bubbleAt(index);
        if (!visible) {
          bubble?.hide();
          return;
        }
        const center = position + THUMB / 2;
        bubble?.show(formatter(options)(values()[index] ?? 0), hit.offsetLeft + (right ? width - center : center), -16);
      });
    }
  }

  const follow = follower(thumbs, render);

  function move(index: number, pixel: number, transition: Transition): void {
    targets[index] = pixel;
    thumbs[index]?.to(pixel, transition);
  }

  /** 值从外部、键盘或布局改变时把滑块送过去。 */
  function settle(transition: Transition): void {
    if (!width || drag) return;
    options.values.forEach((value, index) => {
      const pixel = toPixel(value);
      if (targets[index] === undefined) move(index, pixel, "instant");
      else if (targets[index] !== pixel) move(index, pixel, transition);
    });
    follow.kick();
  }

  function state(): void {
    root.toggleAttribute("data-active", hovered || drag !== null);
  }

  function preview(range: [number, number] | null, far: "start" | "end" = "end"): void {
    const element = hit.querySelector<HTMLElement>('[data-part="preview"]');
    if (!element) return;
    element.toggleAttribute("data-shown", range !== null);
    if (!range) return;
    // 轨道相对命中盒缩进 1px 再加 1px 边框。
    element.style.insetInlineStart = `${range[0] - 2}px`;
    element.style.inlineSize = `${range[1] - range[0]}px`;
    element.dataset.round = far;
  }

  function hideHover(immediate: boolean): void {
    clearTimeout(timer);
    timer = undefined;
    pending = null;
    if (options.valuePosition === "tooltip") return;
    const bubble = bubbleAt(0);
    clearTimeout(linger);
    if (immediate || !gliding) bubble?.hide();
    else linger = window.setTimeout(() => bubble?.hide(), BUBBLE_LINGER);
  }

  function hover(clientX: number): void {
    const scale = sliderScale(options);
    const right = rtl();
    const x = Math.min(Math.max(localX(hit, clientX, right), 0), width);
    const value = toValue(clampPixel(x));
    const snapped = THUMB / 2 + scale.percent(value) * (width - THUMB);
    const centers = targets.slice(0, options.values.length).map((pixel) => pixel + THUMB / 2);
    const near = centers.reduce((best, item) => (Math.abs(item - snapped) < Math.abs(best - snapped) ? item : best));
    // 两端直接铺到头,不留缝。
    const end = value <= scale.min ? 0 : value >= scale.max ? width : snapped;
    preview([Math.min(near, end), Math.max(near, end)], end > near ? "end" : "start");
    if (options.showValue === false || options.valuePosition === "tooltip") return;

    const glide = (width - THUMB) / Math.max(1, scale.stops().length - 1) >= GLIDE_GAP;
    gliding = glide;
    const show = () => {
      const bubble = bubbleAt(0);
      if (!bubble) return;
      const top = glide
        ? besideAnchor(area, hit.offsetTop + 4, hit.offsetTop + hit.offsetHeight - 4)
        : hit.offsetTop - 20;
      bubble.show(formatter(options)(value), hit.offsetLeft + (right ? width - snapped : snapped), top, glide);
    };
    clearTimeout(linger);
    if (bubbleAt(0)?.shown) show();
    else {
      pending = show;
      timer ??= window.setTimeout(() => {
        timer = undefined;
        pending?.();
      }, BUBBLE_DELAY);
    }
  }

  /** 拖动与按下:值取吸附后的,像素受范围限制,回调的值由限制后的像素反算。 */
  function point(clientX: number, transition: Transition): void {
    if (!drag) return;
    const { index } = drag;
    let pixel = toPixel(toValue(clampPixel(localX(hit, clientX, rtl()))));
    const other = latest.length > 1 ? targets[1 - index] : undefined;
    let value = toValue(pixel);
    if (other !== undefined) {
      const limit = index === 0 ? other - THUMB / 2 : other + THUMB / 2;
      if (index === 0 ? pixel > limit : pixel < limit) {
        pixel = Math.min(Math.max(limit, 0), width - THUMB);
        value = toValue(pixel);
      }
      const bound = latest[1 - index] as number;
      value = index === 0 ? Math.min(value, bound) : Math.max(value, bound);
    }
    move(index, pixel, transition);
    if (value !== latest[index]) {
      latest = [...latest];
      latest[index] = value;
      options.onValueChange(latest);
    }
    follow.kick();
  }

  function release(event: PointerEvent): void {
    if (!drag || event.pointerId !== drag.pointer) return;
    if (event.type === "lostpointercapture" && event.target !== hit) return;
    const { index } = drag;
    drag = null;
    // 快速点击松手时弹簧还在途中,要落到最后回调的值上。
    move(index, toPixel(latest[index] as number), "moderate");
    preview(null);
    state();
    follow.kick();
  }

  hit.addEventListener(
    "pointerdown",
    (event) => {
      if (options.disabled || event.button !== 0 || !event.isPrimary || width <= THUMB) return;
      event.preventDefault();
      blurWithin(root);
      hit.setPointerCapture(event.pointerId);
      const pixel = clampPixel(localX(hit, event.clientX, rtl()));
      latest = [...options.values];
      const [first = 0, second] = targets.slice(0, latest.length);
      // 等距取第一个。
      const index = second !== undefined && Math.abs(pixel - second) < Math.abs(pixel - first) ? 1 : 0;
      drag = { pointer: event.pointerId, index, direct: false };
      preview(null);
      hideHover(true);
      state();
      point(event.clientX, "moderate");
    },
    listen,
  );
  hit.addEventListener(
    "pointermove",
    (event) => {
      if (drag) {
        if (event.pointerId === drag.pointer) point(event.clientX, "instant");
      } else if (event.pointerType === "mouse" && !options.disabled && width > THUMB) {
        if (!hovered) {
          hovered = true;
          state();
          follow.kick();
        }
        hover(event.clientX);
      }
    },
    listen,
  );
  hit.addEventListener(
    "pointerleave",
    () => {
      hovered = false;
      preview(null);
      hideHover(false);
      state();
      follow.kick();
    },
    listen,
  );
  hit.addEventListener("pointerup", release, listen);
  hit.addEventListener("pointercancel", release, listen);
  hit.addEventListener("lostpointercapture", release, listen);

  // 量好轨道之前滑块与填充是隐藏的,首次量到时直接放好。
  const resize = new ResizeObserver(() => {
    const next = hit.offsetWidth;
    if (next === width) return;
    const first = width === 0;
    width = next;
    if (!width) return;
    if (first) targets.length = 0;
    root.setAttribute("data-ready", "");
    settle("moderate");
  });
  resize.observe(hit);
  const unshare = shared(root, () => options, events.signal);

  return {
    update(next) {
      options = next;
      targets.length = Math.min(targets.length, next.values.length);
      settle("moderate");
      follow.kick();
    },
    destroy() {
      events.abort();
      unshare();
      resize.disconnect();
      follow.destroy();
      for (const thumb of thumbs) thumb.stop();
      for (const bubble of bubbles.values()) bubble.destroy();
      clearTimeout(timer);
      clearTimeout(linger);
    },
  };
}

function rowBehavior(root: HTMLElement, initial: SliderBehaviorOptions): Behavior<SliderBehaviorOptions> {
  let options = initial;
  const events = new AbortController();
  const listen = { signal: events.signal };
  const hit = root.querySelector<HTMLElement>(':scope > [data-part="hit"]') as HTMLElement;
  const row = hit.querySelector<HTMLElement>(':scope > [data-part="row"]') as HTMLElement;
  const part = (name: string) => row.querySelector<HTMLElement>(`:scope > [data-part="${name}"]`);
  const bubble = createBubble(root.querySelector<HTMLElement>(':scope > [data-part="bubble"]') ?? undefined);
  let drag: Drag | null = null;
  let latest = 0;
  let width = 0;
  /** 已填充比例。 */
  const position = channel();
  /** 处于最小值时的补偿,标记线才不会看不见。 */
  const offset = channel();
  let target: number | undefined;
  let timer: number | undefined;
  let pending: (() => void) | null = null;
  let linger: number | undefined;
  let gliding = false;

  const rtl = () => getComputedStyle(root).direction === "rtl";
  const scrubber = () => options.variant === "scrubber";

  /** 比例 `p` 处的填充边缘。 */
  const edge = (p: number, z: number) => (scrubber() ? p * width : p * width + 20 - 20 * p - 2.5 * z);

  function render(): void {
    if (!width) return;
    const p = position.get();
    const z = offset.get();
    const filled = Math.max(0, edge(p, z));
    const fill = part("fill");
    if (fill) fill.style.inlineSize = `${filled}px`;
    const line = part("line");
    if (line) line.style.insetInlineStart = `${scrubber() ? p * width - 9 + z : p * width + 11 - 24 * p}px`;
    const grip = part("grip");
    if (grip) grip.style.insetInlineStart = `${p * width - 8 + z}px`;
    const dots = part("dots");
    if (dots) {
      dots.style.maskImage = `linear-gradient(${rtl() ? "to left" : "to right"}, transparent ${filled}px, #000 ${filled + 2}px)`;
    }
  }

  const follow = follower([position, offset], render);

  function go(value: number, transition: Transition): void {
    const scale = sliderScale(options);
    target = scale.percent(value);
    position.to(target, transition);
    offset.to(value <= scale.min ? (scrubber() ? 17 : 8) : 0, transition === "instant" && !drag ? "instant" : "fast");
    follow.kick();
  }

  /** 指针处的步值:pips 按点位取整,scrubber 按比例后吸附。 */
  function valueAt(clientX: number): number {
    const scale = sliderScale(options);
    const ratio = Math.min(1, Math.max(0, localX(row, clientX, rtl()) / width));
    if (scrubber()) return scale.snap(scale.min + ratio * (scale.max - scale.min));
    const stops = scale.stops();
    return stops[Math.round(ratio * (stops.length - 1))] ?? scale.min;
  }

  function preview(range: [number, number] | null): void {
    const element = part("preview");
    if (!element) return;
    element.toggleAttribute("data-shown", range !== null);
    if (!range) return;
    element.style.insetInlineStart = `${range[0]}px`;
    element.style.inlineSize = `${range[1] - range[0]}px`;
  }

  function hideHover(immediate: boolean): void {
    clearTimeout(timer);
    timer = undefined;
    pending = null;
    clearTimeout(linger);
    if (immediate || !gliding) bubble.hide();
    else linger = window.setTimeout(() => bubble.hide(), BUBBLE_LINGER);
  }

  function hover(clientX: number): void {
    const scale = sliderScale(options);
    const value = valueAt(clientX);
    const q = scale.percent(value);
    const from = edge(position.get(), offset.get());
    const to = q <= 0 ? 0 : q >= 1 ? width : edge(q, 0);
    preview([Math.min(from, to), Math.max(from, to)]);

    const anchor = scrubber() ? q * width : q * width + 12 - 24 * q;
    const glide = (scale.step / (scale.max - scale.min || 1)) * width >= GLIDE_GAP;
    gliding = glide;
    clearTimeout(linger);
    const show = () => {
      const x = hit.offsetLeft + row.clientLeft + (rtl() ? width - anchor : anchor);
      const top = glide
        ? besideAnchor(root, hit.offsetTop - 6, hit.offsetTop + row.offsetHeight + 6)
        : hit.offsetTop - 30;
      bubble.show(formatter(options)(value), x, top, glide);
    };
    if (bubble.shown) show();
    else {
      pending = show;
      timer ??= window.setTimeout(() => {
        timer = undefined;
        pending?.();
      }, BUBBLE_DELAY);
    }
  }

  function point(clientX: number, first: boolean): void {
    const value = valueAt(clientX);
    const changed = value !== latest;
    latest = value;
    // scrubber 贴着指针;pips 每跨一格弹一次。
    if (first) go(value, drag?.direct ? "instant" : "fast");
    else if (changed) go(value, scrubber() ? "instant" : "fast");
    if (changed) options.onValueChange([value]);
  }

  function setHovered(next: boolean): void {
    root.toggleAttribute("data-hover", next);
  }

  hit.addEventListener(
    "pointerdown",
    (event) => {
      if (options.disabled || event.button !== 0 || !event.isPrimary || !width) return;
      event.preventDefault();
      blurWithin(root);
      hit.setPointerCapture(event.pointerId);
      drag = { pointer: event.pointerId, index: 0, direct: (event.target as HTMLElement).dataset.part === "grip" };
      latest = options.values[0] ?? 0;
      preview(null);
      hideHover(true);
      point(event.clientX, true);
    },
    listen,
  );
  hit.addEventListener(
    "pointermove",
    (event) => {
      if (drag) {
        if (event.pointerId === drag.pointer) point(event.clientX, false);
      } else if (event.pointerType === "mouse" && !options.disabled && width) {
        setHovered(true);
        hover(event.clientX);
      }
    },
    listen,
  );
  hit.addEventListener(
    "pointerleave",
    () => {
      setHovered(false);
      preview(null);
      hideHover(false);
    },
    listen,
  );
  const release = (event: PointerEvent) => {
    if (!drag || event.pointerId !== drag.pointer) return;
    if (event.type === "lostpointercapture" && event.target !== hit) return;
    drag = null;
  };
  hit.addEventListener("pointerup", release, listen);
  hit.addEventListener("pointercancel", release, listen);
  hit.addEventListener("lostpointercapture", release, listen);

  const resize = new ResizeObserver(() => {
    const next = row.clientWidth;
    if (next === width) return;
    const first = width === 0;
    width = next;
    if (!width) return;
    root.setAttribute("data-ready", "");
    if (first) go(options.values[0] ?? 0, "instant");
    else follow.kick();
  });
  resize.observe(row);
  const unshare = shared(root, () => options, events.signal);

  return {
    update(next) {
      const variantChanged = next.variant !== options.variant;
      options = next;
      const value = next.values[0] ?? 0;
      if (!width) return;
      if (!drag && (variantChanged || sliderScale(next).percent(value) !== target)) go(value, "fast");
      else follow.kick();
    },
    destroy() {
      events.abort();
      unshare();
      resize.disconnect();
      follow.destroy();
      position.stop();
      offset.stop();
      bubble.destroy();
      clearTimeout(timer);
      clearTimeout(linger);
    },
  };
}

export function sliderBehavior(root: HTMLElement, options: SliderBehaviorOptions): Behavior<SliderBehaviorOptions> {
  return options.design === "compact" ? compactBehavior(root, options) : rowBehavior(root, options);
}
