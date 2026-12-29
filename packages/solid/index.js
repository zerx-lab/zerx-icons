import { attributes, body } from "@zerx-icons/core";
import { createComponent, createUniqueId, mergeProps, splitProps } from "solid-js";
import { Dynamic } from "solid-js/web";

// 用 Dynamic 而不是 JSX:发布的就是普通 JS,客户端与服务端共用一份,不要求使用者编译依赖。
export function createIcon(_name, icon) {
  return (props) => {
    const [options, rest] = splitProps(props, ["size", "label", "strokeWidth", "badge", "badgeTone"]);
    const id = createUniqueId();
    return createComponent(Dynamic, mergeProps({ component: "svg" }, () => ({ ...attributes(icon, options), innerHTML: body(icon, id, options) }), rest));
  };
}
