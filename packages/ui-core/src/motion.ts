/**
 * 所有 Web 原语共用的动画引擎:按时间解析求值的弹簧与缓出曲线,整页一个帧循环。
 * 档位与曲线只来自 `tokens.ts`。每帧只写样式,不读布局。
 */
import { easeExit, spring, type Tier } from "./tokens";

export type { Tier } from "./tokens";

/**
 * `tokens.ts` 里 `timings` 的一项,时长单位是秒:带 `bounce` 的是弹簧,带 `curve`(`cubic-bezier()`
 * 控制点)的是缓动。只给参照专用时长用(docs/components.md 列出的地方)。
 */
export type Timing =
  | { readonly duration: number; readonly bounce: number }
  | { readonly duration: number; readonly curve: readonly [number, number, number, number] };

/** 档位名:弹簧进场;`{ exit }`:该档位的缓出退场;`Timing`:参照专用时长;`"instant"`:直接到位。 */
export type Transition = Tier | { exit: Tier } | Timing | "instant";

/**
 * `x`/`y` 写到 `translate`,`scale*` 写到 `scale`(不占用 `transform`);
 * `cornerTop`/`cornerBottom` 是 `--zx-radius-merged` 的倍数。
 */
export interface Values {
  x?: number;
  y?: number;
  scale?: number;
  scaleX?: number;
  scaleY?: number;
  opacity?: number;
  width?: number;
  height?: number;
  blur?: number;
  cornerTop?: number;
  cornerBottom?: number;
  /** 滚动位置。到位后用 `forget` 交还给用户。 */
  scrollTop?: number;
  /** 单行 grid 的轨道,写成 `grid-template-rows: <n>fr`;`1` 时清掉,交回样式表。 */
  rows?: number;
}

export type ChannelName = keyof Values;

export interface AnimateOptions {
  /** 起点。不给就从当前值(含速度)继续。 */
  from?: Values;
  /** 起始速度(每秒),拖动松手时交给弹簧。 */
  velocity?: Values;
  /** 秒。 */
  delay?: number;
  /** 本次指定的值全部到位后调用;被后续调用改掉任一值则不再调用。 */
  onComplete?: () => void;
}

export interface Clock {
  /** 毫秒。 */
  now(): number;
  request(callback: () => void): number;
  cancel(handle: number): void;
}

export interface ManualClock extends Clock {
  /** 按 `step` 毫秒一帧向前推进 `ms` 毫秒;`advance(0)` 只跑一帧。 */
  advance(ms: number, step?: number): void;
}

interface SpringCurve {
  omega: number;
  zeta: number;
}

interface Group {
  remaining: number;
  cancelled: boolean;
  onComplete: () => void;
}

interface Channel {
  value: number;
  /** 每秒。 */
  velocity: number;
  from: number;
  to: number;
  fromVelocity: number;
  start: number;
  duration: number;
  /** `null` 表示缓出曲线。 */
  curve: SpringCurve | null;
  /** 缓动的 `cubic-bezier()` 控制点,默认是退场曲线。 */
  ease?: readonly [number, number, number, number];
  running: boolean;
  group: Group | null;
}

interface ElementState {
  element: HTMLElement;
  channels: Map<ChannelName, Channel>;
}

const browserClock: Clock = {
  now: () => performance.now(),
  request: (callback) => requestAnimationFrame(() => callback()),
  cancel: (handle) => cancelAnimationFrame(handle),
};

const identity: Partial<Record<ChannelName, number>> = {
  x: 0,
  y: 0,
  scale: 1,
  scaleX: 1,
  scaleY: 1,
  opacity: 1,
  blur: 0,
  cornerTop: 1,
  cornerBottom: 1,
  rows: 1,
};

// 与 `motion` 的 duration + bounce 弹簧一致:在 `duration` 时只剩 0.1% 的距离。
const restRatio = 0.001;

function resolveSpring(duration: number, bounce: number): SpringCurve {
  const zeta = Math.max(1 - bounce, 0.05);
  let settle: number; // omega * duration
  if (zeta < 1) {
    settle = Math.log(zeta / Math.sqrt(1 - zeta * zeta) / restRatio) / zeta;
  } else {
    // 临界阻尼没有闭式解,牛顿迭代次数与 `motion` 相同。
    settle = 5;
    for (let i = 1; i < 12; i++) {
      const decay = Math.exp(-settle);
      settle -= (decay * (settle + 1) - restRatio) / (-settle * decay);
    }
  }
  return { omega: settle / duration, zeta };
}

const curves = new Map<Tier, SpringCurve>();

function curveOf(tier: Tier): SpringCurve {
  let curve = curves.get(tier);
  if (!curve) {
    curve = resolveSpring(spring[tier].duration, spring[tier].bounce);
    curves.set(tier, curve);
  }
  return curve;
}

/** 按数值缓存:数值相同就是同一条曲线,反复传入(即使是新对象)不会重启在途的动画。 */
const timingCurves = new Map<string, SpringCurve>();

function timingCurve({ duration, bounce }: Extract<Timing, { bounce: number }>): SpringCurve {
  const key = `${duration}/${bounce}`;
  let curve = timingCurves.get(key);
  if (!curve) {
    curve = resolveSpring(duration, bounce);
    timingCurves.set(key, curve);
  }
  return curve;
}

function bezier(a: number, b: number, s: number): number {
  const u = 1 - s;
  return 3 * u * u * s * a + 3 * u * s * s * b + s * s * s;
}

function bezierSlope(a: number, b: number, s: number): number {
  const u = 1 - s;
  return 3 * u * u * a + 6 * u * s * (b - a) + 3 * s * s * (1 - b);
}

/** 写入 `channel` 在 `now` 时的值与速度,返回是否已经到位。 */
function sample(channel: Channel, now: number): boolean {
  const t = now - channel.start;
  if (t <= 0) {
    channel.value = channel.from;
    channel.velocity = channel.fromVelocity;
    return false;
  }
  if (t >= channel.duration) {
    channel.value = channel.to;
    channel.velocity = 0;
    return true;
  }
  const { curve, from, to } = channel;
  if (!curve) {
    const [x1, y1, x2, y2] = channel.ease ?? easeExit;
    const progress = t / channel.duration;
    let low = 0;
    let high = 1;
    let s = progress;
    for (let i = 0; i < 24; i++) {
      if (bezier(x1, x2, s) < progress) low = s;
      else high = s;
      s = (low + high) / 2;
    }
    const slopeX = bezierSlope(x1, x2, s);
    channel.value = from + (to - from) * bezier(y1, y2, s);
    channel.velocity = slopeX > 1e-6 ? ((to - from) * bezierSlope(y1, y2, s)) / slopeX / channel.duration : 0;
    return false;
  }
  const { omega, zeta } = curve;
  const offset = from - to;
  const v0 = channel.fromVelocity;
  if (zeta === 1) {
    const b = v0 + omega * offset;
    const decay = Math.exp(-omega * t);
    channel.value = to + decay * (offset + b * t);
    channel.velocity = decay * (v0 - omega * b * t);
  } else {
    const rate = zeta * omega;
    const damped = omega * Math.sqrt(1 - zeta * zeta);
    const b = (v0 + rate * offset) / damped;
    const decay = Math.exp(-rate * t);
    const cos = Math.cos(damped * t);
    const sin = Math.sin(damped * t);
    channel.value = to + decay * (offset * cos + b * sin);
    channel.velocity = decay * ((b * damped - rate * offset) * cos - (offset * damped + rate * b) * sin);
  }
  return false;
}

let clock: Clock = browserClock;
let timeScale = 1;
let baseVirtual = 0;
let baseReal = 0;
let scheduled = 0;
let tasks: { run: (() => void) | null }[] = [];
const states = new WeakMap<Element, ElementState>();
const active = new Set<ElementState>();

/** 动画时间,单位秒;受 `setTimeScale` 影响。 */
export function now(): number {
  return baseVirtual + ((clock.now() - baseReal) / 1000) * timeScale;
}

function schedule(): void {
  if (!scheduled) scheduled = clock.request(tick);
}

/** 换掉时钟;传 `null` 换回 `requestAnimationFrame`。 */
export function setClock(next: Clock | null): void {
  baseVirtual = now();
  if (scheduled) {
    clock.cancel(scheduled);
    scheduled = 0;
  }
  clock = next ?? browserClock;
  baseReal = clock.now();
  if (active.size > 0 || tasks.length > 0) schedule();
}

/** `0.1` 即十分之一速度播放。 */
export function setTimeScale(scale: number): void {
  baseVirtual = now();
  baseReal = clock.now();
  timeScale = scale;
}

export function createManualClock(): ManualClock {
  let time = 0;
  let nextHandle = 1;
  const queue = new Map<number, () => void>();
  return {
    now: () => time,
    request(callback) {
      const handle = nextHandle++;
      queue.set(handle, callback);
      return handle;
    },
    cancel(handle) {
      queue.delete(handle);
    },
    advance(ms, step = 1000 / 60) {
      const end = time + ms;
      do {
        time = Math.min(end, time + step);
        const callbacks = [...queue.values()];
        queue.clear();
        for (const callback of callbacks) callback();
      } while (time < end);
    },
  };
}

let reducedOverride: boolean | null = null;
let reducedQuery: MediaQueryList | null = null;

export function reducedMotion(): boolean {
  if (reducedOverride !== null) return reducedOverride;
  reducedQuery ??= globalThis.matchMedia?.("(prefers-reduced-motion: reduce)") ?? null;
  return reducedQuery?.matches ?? false;
}

/** 测试与调试用;`null` 表示跟随系统。 */
export function setReducedMotion(value: boolean | null): void {
  reducedOverride = value;
}

/** 在下一帧、写动画样式之前运行一次。返回取消函数。原语的测量都走这里。 */
export function frame(run: () => void): () => void {
  const task: { run: (() => void) | null } = { run };
  tasks.push(task);
  schedule();
  return () => {
    task.run = null;
  };
}

function write({ element, channels }: ElementState): void {
  const { style } = element;
  const x = channels.get("x");
  const y = channels.get("y");
  if (x || y) {
    const dx = x?.value ?? 0;
    const dy = y?.value ?? 0;
    style.translate = dx || dy ? `${dx}px ${dy}px` : "";
  }
  const scale = channels.get("scale");
  const scaleX = channels.get("scaleX");
  const scaleY = channels.get("scaleY");
  if (scale || scaleX || scaleY) {
    const sx = (scale?.value ?? 1) * (scaleX?.value ?? 1);
    const sy = (scale?.value ?? 1) * (scaleY?.value ?? 1);
    style.scale = sx === 1 && sy === 1 ? "" : `${sx} ${sy}`;
  }
  const opacity = channels.get("opacity");
  if (opacity) style.opacity = String(Math.min(1, Math.max(0, opacity.value)));
  const width = channels.get("width");
  if (width) style.width = `${Math.max(0, width.value)}px`;
  const height = channels.get("height");
  if (height) style.height = `${Math.max(0, height.value)}px`;
  const rows = channels.get("rows");
  if (rows) style.gridTemplateRows = rows.value === 1 ? "" : `${Math.max(0, rows.value)}fr`;
  const blur = channels.get("blur");
  if (blur) style.filter = blur.value > 0.01 ? `blur(${blur.value}px)` : "";
  const scroll = channels.get("scrollTop");
  if (scroll) element.scrollTop = scroll.value;
  const top = channels.get("cornerTop");
  if (top) {
    const radius = top.value === 1 ? "" : `calc(var(--zx-radius-merged) * ${Math.max(0, top.value)})`;
    style.borderTopLeftRadius = radius;
    style.borderTopRightRadius = radius;
  }
  const bottom = channels.get("cornerBottom");
  if (bottom) {
    const radius = bottom.value === 1 ? "" : `calc(var(--zx-radius-merged) * ${Math.max(0, bottom.value)})`;
    style.borderBottomLeftRadius = radius;
    style.borderBottomRightRadius = radius;
  }
}

function tick(): void {
  scheduled = 0;
  const queued = tasks;
  tasks = [];
  for (const task of queued) task.run?.();
  const time = now();
  const completed: Group[] = [];
  for (const state of active) {
    let running = false;
    for (const channel of state.channels.values()) {
      if (!channel.running) continue;
      if (sample(channel, time)) {
        channel.running = false;
        if (channel.group && --channel.group.remaining === 0) completed.push(channel.group);
      } else {
        running = true;
      }
    }
    write(state);
    if (!running) active.delete(state);
  }
  for (const group of completed) {
    if (!group.cancelled) group.onComplete();
  }
  if (active.size > 0 || tasks.length > 0) schedule();
}

/**
 * 让 `element` 的若干值过渡到 `to`。打断时从当前位置和速度继续(退场曲线只保持位置)。
 * 开启减少动态效果时,除 `opacity` 外全部直接到位。起点在调用当下就写到元素上。
 */
export function animate(
  element: HTMLElement,
  to: Values,
  transition: Transition,
  options?: AnimateOptions,
): void {
  let state = states.get(element);
  if (!state) {
    state = { element, channels: new Map() };
    states.set(element, state);
  }
  const time = now();
  const reduced = reducedMotion();
  const group: Group | null = options?.onComplete
    ? { remaining: 0, cancelled: false, onComplete: options.onComplete }
    : null;
  let curve: SpringCurve | null = null;
  let ease: Channel["ease"];
  let duration = 0;
  if (typeof transition === "object") {
    // 按 `duration` 分辨:`spring.<tier>` 本身也带 `exit`,直接当 `Timing` 传进来时不能误认。
    if ("duration" in transition) {
      duration = transition.duration;
      if ("curve" in transition) ease = transition.curve;
      else curve = timingCurve(transition);
    } else {
      duration = spring[transition.exit].exit;
    }
  } else if (transition !== "instant") {
    curve = curveOf(transition);
    duration = spring[transition].duration;
  }
  let running = false;

  for (const key in to) {
    const name = key as ChannelName;
    const target = to[name];
    if (target === undefined) continue;
    const from = options?.from?.[name];
    let channel = state.channels.get(name);
    if (!channel) {
      const value = from ?? identity[name] ?? target;
      channel = {
        value,
        velocity: 0,
        from: value,
        to: value,
        fromVelocity: 0,
        start: time,
        duration: 0,
        curve: null,
        running: false,
        group: null,
      };
      state.channels.set(name, channel);
    } else if (from !== undefined) {
      channel.value = from;
      channel.velocity = 0;
      channel.running = false;
    } else if (channel.running) {
      sample(channel, time);
    }
    const velocity = options?.velocity?.[name];
    if (velocity !== undefined) channel.velocity = velocity;
    if (channel.group) channel.group.cancelled = true;
    channel.group = null;

    if (transition === "instant" || (reduced && name !== "opacity")) {
      channel.value = channel.to = target;
      channel.velocity = 0;
      channel.running = false;
      continue;
    }
    // 目标和曲线都没变就让它接着走,否则反复调用会让曲线一直停在开头。
    const same =
      channel.running &&
      channel.to === target &&
      channel.curve === curve &&
      channel.ease === ease &&
      channel.duration === duration;
    if (!same) {
      if (!channel.running && channel.value === target && channel.velocity === 0) continue;
      channel.from = channel.value;
      channel.fromVelocity = channel.velocity;
      channel.to = target;
      channel.start = time + (options?.delay ?? 0);
      channel.curve = curve;
      channel.ease = ease;
      channel.duration = duration;
      channel.running = true;
    }
    if (group) {
      group.remaining++;
      channel.group = group;
    }
    running = true;
  }

  write(state);
  if (running) {
    active.add(state);
    schedule();
  }
  if (group && group.remaining === 0) {
    frame(() => {
      if (!group.cancelled) group.onComplete();
    });
  }
}

/** 停在当前帧,丢弃未触发的回调。 */
export function stop(element: HTMLElement): void {
  const state = states.get(element);
  if (!state) return;
  const time = now();
  for (const channel of state.channels.values()) {
    if (channel.group) channel.group.cancelled = true;
    channel.group = null;
    if (!channel.running) continue;
    sample(channel, time);
    channel.running = false;
    channel.velocity = 0;
  }
  active.delete(state);
}

/** 不再管理这些值,元素上的样式保持原样(比如展开完成后自己写 `height: auto`)。 */
export function forget(element: HTMLElement, ...names: ChannelName[]): void {
  const state = states.get(element);
  if (!state) return;
  for (const name of names) {
    const group = state.channels.get(name)?.group;
    if (group) group.cancelled = true;
    state.channels.delete(name);
  }
}

/** 当前帧的值;没有被动画过返回 `undefined`。 */
export function current(element: HTMLElement, name: ChannelName): number | undefined {
  const channel = states.get(element)?.channels.get(name);
  if (channel?.running) sample(channel, now());
  return channel?.value;
}

export function isAnimating(element: HTMLElement): boolean {
  const state = states.get(element);
  return state !== undefined && active.has(state);
}
