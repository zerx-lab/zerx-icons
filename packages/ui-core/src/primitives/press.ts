/**
 * 按下反馈。指针与键盘用同一个属性 `data-pressed`,样式只认它(不用 `:active`):
 * 按下当帧设上,移出即撤、移回再设,移出后松开不触发;Space/Enter 按住期间同样显示。
 */
import type { Behavior } from "../behavior";
import { isDisabled } from "./dom";

export interface PressOptions {
  /** 委托给 `root` 里匹配它的后代;不给就是 `root` 自己。 */
  selector?: string;
  disabled?: boolean;
}

export function behavior(root: HTMLElement, initial: PressOptions = {}): Behavior<PressOptions> {
  let options = initial;
  let pressed: HTMLElement | null = null;
  /** 只在按住期间挂在 `document` 上的监听;页面上几百个按钮也不常驻。 */
  let holding: AbortController | null = null;
  const events = new AbortController();
  const listen = { signal: events.signal };

  function targetOf(event: Event): HTMLElement | null {
    if (options.disabled) return null;
    const target = options.selector ? (event.target as Element).closest<HTMLElement>(options.selector) : root;
    return target && root.contains(target) && !isDisabled(target) ? target : null;
  }

  function release(): void {
    holding?.abort();
    holding = null;
    pressed?.removeAttribute("data-pressed");
    pressed = null;
  }

  function press(target: HTMLElement): AbortSignal {
    release();
    pressed = target;
    target.setAttribute("data-pressed", "");
    holding = new AbortController();
    return holding.signal;
  }

  root.addEventListener(
    "pointerdown",
    (event) => {
      if (event.button !== 0) return;
      const target = targetOf(event);
      if (!target) return;
      const signal = press(target);
      // 触屏有隐式指针捕获,不发 `pointerleave`,所以移出移回按坐标判断。
      document.addEventListener(
        "pointermove",
        (move) => target.toggleAttribute("data-pressed", target.contains(document.elementFromPoint(move.clientX, move.clientY))),
        { signal, passive: true },
      );
      document.addEventListener("pointerup", release, { signal });
      document.addEventListener("pointercancel", release, { signal });
    },
    listen,
  );
  root.addEventListener(
    "keydown",
    (event) => {
      if ((event.key !== " " && event.key !== "Enter") || event.repeat) return;
      // 输入框里的回车和空格不是按压。
      if (!options.selector && event.target !== root) return;
      if ((event.target as Element).matches("textarea, input:not([type=button], [type=checkbox], [type=radio])")) return;
      const target = targetOf(event);
      if (!target) return;
      // 空格不会激活链接。
      if (event.key === " " && target.matches("a[href]")) return;
      const signal = press(target);
      document.addEventListener("keyup", release, { signal });
      // 回车打开弹层后焦点走了,`keyup` 可能落不到这里。
      target.addEventListener("focusout", release, { signal });
    },
    listen,
  );

  return {
    update(next) {
      options = next;
      if (next.disabled) release();
    },
    destroy() {
      release();
      events.abort();
    },
  };
}
