/**
 * 滚动位置的弹簧:slow 档时长、不回弹。目标每帧重读,内容中途变高也能追上。
 * 打断时停在当前位置,滚动位置交还给用户。开启减少动态效果时直接到位。
 */
import { animate, forget, frame, stop } from "../motion";
import { spring } from "../tokens";

const GLIDE = { duration: spring.slow.duration, bounce: 0 } as const;

export interface ScrollGlide {
  readonly active: boolean;
  /** 滑到 `target()`;滑动中再次调用只换目标。 */
  to(target: () => number, onComplete?: () => void): void;
  cancel(): void;
}

export function scrollGlide(viewport: HTMLElement): ScrollGlide {
  let cancelFrame: (() => void) | null = null;
  let active = false;
  let target: () => number = () => 0;
  let done: (() => void) | undefined;

  function end(): void {
    active = false;
    cancelFrame?.();
    cancelFrame = null;
    forget(viewport, "scrollTop");
  }

  function step(from?: number): void {
    animate(viewport, { scrollTop: target() }, GLIDE, {
      ...(from !== undefined && { from: { scrollTop: from } }),
      onComplete: () => {
        end();
        done?.();
      },
    });
    cancelFrame = frame(() => step());
  }

  return {
    get active() {
      return active;
    },
    to(next, onComplete) {
      target = next;
      done = onComplete;
      if (active) return;
      active = true;
      step(viewport.scrollTop);
    },
    cancel() {
      if (!active) return;
      stop(viewport);
      end();
    },
  };
}
