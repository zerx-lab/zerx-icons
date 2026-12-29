import { attributes, body } from "@zerx-icons/core";
import { defineComponent, h, useId } from "vue";

export function createIcon(name, icon) {
  return defineComponent({
    name,
    props: { size: [Number, String], label: String, strokeWidth: [Number, String] },
    setup(props) {
      const innerHTML = body(icon, useId());
      return () => h("svg", { ...attributes(icon, props), innerHTML });
    },
  });
}
