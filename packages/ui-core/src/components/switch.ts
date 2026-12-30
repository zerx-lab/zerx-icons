/**
 * Switch 的框架无关部分。样式在 `styles/switch.css`,手感记录在 `components/switch/craft.md`。
 *
 * 标记(各框架必须一致),`labelId` 是框架生成的稳定 id:
 *
 * ```
 * <div {...switchAttrs(options)}>                           ← switchBehavior
 *   <button {...switchTrackAttrs({ checked, disabled, labelId })}>
 *     <span data-part="thumb" aria-hidden="true" />
 *   </button>
 *   <span data-part="label" id={labelId}>{label}</span>
 * </div>
 * ```
 *
 * - `checked` 由框架持有(非受控时框架自己保存)。整行的点击、拖动、Space、Enter 都经行为回调,
 *   框架不要另绑。
 * - 滑块的位置与形状由行为按轨道的实际尺寸写;挂载前的静止位置由样式给出。
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import { animate, current, frame, stop, type Transition } from "../motion";

export type SwitchSize = "default" | "compact";

export interface SwitchOptions {
  checked: boolean;
  disabled?: boolean | undefined;
  size?: SwitchSize | undefined;
}

export function switchAttrs({ checked, disabled, size }: SwitchOptions): Attrs {
  return {
    class: "zx-switch",
    "data-state": checked ? "checked" : "unchecked",
    "data-disabled": flag(disabled),
    "data-zx-size": size,
  };
}

export function switchTrackAttrs({
  checked,
  disabled,
  labelId,
}: {
  checked: boolean;
  disabled?: boolean | undefined;
  labelId: string;
}): Attrs {
  return {
    type: "button",
    role: "switch",
    ...(disabled && { disabled: true }),
    "data-part": "track",
    "aria-checked": checked ? "true" : "false",
    "aria-labelledby": labelId,
  };
}

export interface SwitchBehaviorOptions {
  checked: boolean;
  disabled?: boolean | undefined;
  onCheckedChange: (checked: boolean) => void;
}

/** 滑块四周留白。 */
const INSET = 2;
/** 悬停时加宽。 */
const HOVER_GROW = 2;
/** 移动不到它仍算点击。 */
const DRAG_THRESHOLD = 2;

interface Press {
  pointer: number;
  startX: number;
  /** 按下时滑块画出的位置。 */
  base: number;
  dragging: boolean;
  /** 松手前 100ms 内的位置,算松手速度用。 */
  samples: { time: number; x: number }[];
}

export function switchBehavior(root: HTMLElement, initial: SwitchBehaviorOptions): Behavior<SwitchBehaviorOptions> {
  let options = initial;
  const track = root.querySelector<HTMLElement>(':scope > [data-part="track"]');
  const thumb = track?.querySelector<HTMLElement>(':scope > [data-part="thumb"]') ?? null;
  const events = new AbortController();
  const listen = { signal: events.signal };
  let press: Press | null = null;
  let hovered = false;
  let keyHeld = false;
  /** 拖动松手到下一帧之间:丢掉随之而来的 click,停靠留到那一帧。 */
  let releasing = false;
  let cancelFrame: (() => void) | null = null;
  let size = "";

  const rtl = () => getComputedStyle(root).direction === "rtl";

  /** 按轨道的实际尺寸算滑块矩形:静止边长是轨道高减两侧留白,按压时加宽、压扁各四分之一。 */
  function rect(shape: "rest" | "hover" | "press"): { x: number; y: number; width: number; height: number } | null {
    if (!track || track.offsetWidth === 0) return null;
    const rest = track.offsetHeight - INSET * 2;
    const squash = shape === "press" ? Math.round(rest / 4) : 0;
    const width = rest + (shape === "hover" ? HOVER_GROW : squash);
    // 开启时多出来的宽度向左长;RTL 整体镜像。
    const atEnd = options.checked !== rtl();
    return {
      x: atEnd ? track.offsetWidth - INSET - width : INSET,
      y: INSET + squash / 2,
      width,
      height: rest - squash,
    };
  }

  function place(transition: Transition, velocity?: number): void {
    if (!thumb) return;
    const to = rect(press || keyHeld ? "press" : hovered ? "hover" : "rest");
    if (!to) return;
    // 拖动中横向位置归指针。
    const values = press?.dragging ? { y: to.y, width: to.width, height: to.height } : to;
    animate(thumb, values, transition, velocity === undefined ? undefined : { velocity: { x: velocity } });
  }

  function setHovered(next: boolean): void {
    if (next === hovered) return;
    hovered = next;
    root.toggleAttribute("data-hovered", next);
    place("moderate");
  }

  root.addEventListener(
    "pointerenter",
    (event) => {
      if (event.pointerType === "mouse" && !options.disabled) setHovered(true);
    },
    listen,
  );
  root.addEventListener("pointerleave", () => setHovered(false), listen);

  root.addEventListener(
    "pointerdown",
    (event) => {
      if (options.disabled || event.button !== 0 || !event.isPrimary || !thumb) return;
      root.setPointerCapture(event.pointerId);
      press = {
        pointer: event.pointerId,
        startX: event.clientX,
        base: current(thumb, "x") ?? rect("rest")?.x ?? INSET,
        dragging: false,
        samples: [],
      };
      place("moderate");
    },
    listen,
  );
  root.addEventListener(
    "pointermove",
    (event) => {
      if (!press || event.pointerId !== press.pointer || !track || !thumb) return;
      const scale = root.getBoundingClientRect().width / root.offsetWidth || 1;
      const dx = (event.clientX - press.startX) / scale;
      if (!press.dragging && Math.abs(dx) < DRAG_THRESHOLD) return;
      press.dragging = true;
      const width = rect("press")?.width ?? 0;
      const x = Math.min(Math.max(press.base + dx, INSET), track.offsetWidth - INSET - width);
      animate(thumb, { x }, "instant");
      press.samples.push({ time: event.timeStamp, x });
      while (press.samples.length > 1 && event.timeStamp - (press.samples[0]?.time ?? 0) > 100) press.samples.shift();
    },
    listen,
  );

  root.addEventListener(
    "pointerup",
    (event) => {
      if (!press || event.pointerId !== press.pointer || !track || !thumb) return;
      const { dragging, samples } = press;
      const width = rect("press")?.width ?? 0;
      press = null;
      const box = root.getBoundingClientRect();
      const outside =
        event.clientX < box.left || event.clientX > box.right || event.clientY < box.top || event.clientY > box.bottom;
      if (!dragging && !outside) {
        place("moderate");
        return;
      }
      releasing = true;
      let velocity: number | undefined;
      if (dragging) {
        velocity = 0;
        const x = current(thumb, "x") ?? INSET;
        // 松手位置过了行程中点为开,与从哪边拖起无关;RTL 下开在左端。
        const middle = (track.offsetWidth - width) / 2;
        const next = rtl() ? x < middle : x > middle;
        const first = samples[0];
        const last = samples[samples.length - 1];
        // 停住超过 40ms 再松手,速度为 0。
        if (first && last && last.time > first.time && event.timeStamp - last.time <= 40) {
          velocity = Math.max(-8000, Math.min(8000, ((last.x - first.x) / (last.time - first.time)) * 1000));
        }
        if (next !== options.checked) options.onCheckedChange(next);
      }
      // 等框架把新状态写回来再停靠:受控且父级没更新时弹回原位。
      cancelFrame = frame(() => {
        releasing = false;
        place("moderate", velocity);
      });
    },
    listen,
  );
  const cancel = (event: PointerEvent) => {
    // 触屏的隐式捕获从子节点转到根时,子节点的 lostpointercapture 也会冒上来。
    if (!press || event.pointerId !== press.pointer || (event.type === "lostpointercapture" && event.target !== root)) {
      return;
    }
    press = null;
    place("moderate");
  };
  root.addEventListener("pointercancel", cancel, listen);
  root.addEventListener("lostpointercapture", cancel, listen);

  root.addEventListener(
    "click",
    () => {
      if (!releasing && !options.disabled) options.onCheckedChange(!options.checked);
    },
    listen,
  );
  root.addEventListener(
    "keydown",
    (event) => {
      if (event.key !== " " || event.repeat || event.target !== track) return;
      keyHeld = true;
      place("moderate");
    },
    listen,
  );
  const releaseKey = () => {
    if (!keyHeld) return;
    keyHeld = false;
    place("moderate");
  };
  root.addEventListener("keyup", releaseKey, listen);
  root.addEventListener("focusout", releaseKey, listen);

  // 轨道换尺寸(尺寸档切换)时滑过去;首次量到时直接放好。
  const resize = new ResizeObserver(() => {
    if (!track || track.offsetWidth === 0) return;
    const next = `${track.offsetWidth} ${track.offsetHeight}`;
    if (next === size) return;
    const first = size === "";
    size = next;
    place(first ? "instant" : "moderate");
  });
  if (track) {
    if (track.offsetWidth > 0) size = `${track.offsetWidth} ${track.offsetHeight}`;
    resize.observe(track);
  }
  place("instant");

  return {
    update(next) {
      const changed = next.checked !== options.checked;
      options = next;
      if (next.disabled) {
        press = null;
        keyHeld = false;
        setHovered(false);
      }
      if (changed && !releasing) place("moderate");
    },
    destroy() {
      events.abort();
      resize.disconnect();
      cancelFrame?.();
      if (thumb) stop(thumb);
      root.removeAttribute("data-hovered");
    },
  };
}
