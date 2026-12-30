/** 每个示例底部的“重放”:重建内容,受控状态一并清空。 */
import { Button } from "@zerx-ui/solid";
import { createComponent, createMemo, createSignal, untrack, type JSX } from "solid-js";
import { Dynamic } from "solid-js/web";

export function Replay(props: { height: number; children: JSX.Element }): JSX.Element {
  const [run, setRun] = createSignal(0);
  // `children` 每读一次就新建一份:换一轮就重读。
  const content = createMemo(() => {
    run();
    return untrack(() => props.children);
  });
  const footer = createComponent(Dynamic, {
    component: "div",
    style: { "margin-top": "auto" },
    get children() {
      return createComponent(Button, {
        variant: "ghost",
        size: "compact",
        onClick: () => setRun(run() + 1),
        children: "Replay",
      });
    },
  });
  return createComponent(Dynamic, {
    component: "div",
    get style() {
      return {
        display: "flex",
        "flex-direction": "column",
        gap: "12px",
        width: "100%",
        "max-width": "520px",
        "min-height": `${props.height}px`,
      };
    },
    get children() {
      return [content as unknown as JSX.Element, footer];
    },
  });
}
