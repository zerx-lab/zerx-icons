// System 页现场演示的交互,结构在 demo-markup.ts。
import { glide } from "./ui.ts";

export function systemDemos() {
  for (const list of document.querySelectorAll<HTMLElement>(".demo [data-glide]")) {
    glide(list, list.dataset["glide"] ?? "button", "nearest" in list.dataset ? { nearest: true, axis: "xy" } : {});
  }

  // 点缝隙时原语会转给亮着的按钮,所以这里只管按钮的 click。
  for (const demo of document.querySelectorAll<HTMLElement>(".hover-demo")) {
    const status = demo.querySelector(".demo-status");
    demo.addEventListener("click", (event) => {
      const button = (event.target as Element).closest("button");
      if (button && status) status.textContent = `Clicked ${button.textContent}.`;
    });
  }

  // 进场动画只在节点插入时播放,换一份克隆即可重播。
  for (const button of document.querySelectorAll("[data-replay]")) {
    button.addEventListener("click", () => {
      for (const stage of button.parentElement?.querySelectorAll("figure > :last-child") ?? []) stage.replaceWith(stage.cloneNode(true));
    });
  }

  for (const button of document.querySelectorAll("[data-springs]")) {
    button.addEventListener("click", () => button.parentElement?.toggleAttribute("data-on"));
  }
}
