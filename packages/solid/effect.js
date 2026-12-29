import { effectAttributes, effectStyle, mountEffect } from "@zerx-icons/core/effect";
import { createComponent, createEffect, mergeProps, onCleanup, onMount, splitProps } from "solid-js";
import { Dynamic } from "solid-js/web";

/** Solid 的 `style` 可以是字符串,也可以是对象。 */
function styleOf({ size, style }) {
  const own = effectStyle({ size });
  return typeof style === "string" ? `width:${own.width};height:${own.height};${style}` : { ...own, ...style };
}

export function defineEffect(_name, effect) {
  return (props) => {
    const [own, options, rest] = splitProps(props, ["size", "label", "style"], ["colors", "level", "speed", "paused", "idle", "activation", "settle", "sound", "params"]);
    let canvas;
    onMount(() => {
      const mounted = mountEffect(canvas, effect, { ...options });
      createEffect(() => mounted.update({ ...options }));
      onCleanup(() => mounted.destroy());
    });
    const reference = (node) => {
      canvas = node;
      if (typeof props.ref === "function") props.ref(node);
    };
    return createComponent(Dynamic, mergeProps({ component: "canvas" }, () => ({ ...effectAttributes(own), style: styleOf(own) }), rest, { ref: reference }));
  };
}
