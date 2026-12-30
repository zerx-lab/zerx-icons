/**
 * `Card`。用渲染函数而不是模板:要看默认插槽里有没有 `CardImage`,横向布局时还要把它
 * 挪到最前、其余子元素包一层。
 */
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/card.css";
import {
  cardAttrs,
  cardDismissAttrs,
  cardOverlayAttrs,
  cardPartAttrs,
  cardState,
  type CardOptions,
} from "@zerx-ui/core/card";
import { close } from "@zerx-ui/core/glyphs";
import { defineComponent, Fragment, h, inject, provide, useId, type VNode } from "vue";
import { cardGroupKey, cardProps, cardTitleKey } from "./card.props.ts";
import CardImage from "./CardImage.vue";
import Icon from "./Icon.vue";

/** `v-for` 与 `<slot />` 转发会套一层 Fragment,展开后才是各个部件。 */
function flatten(nodes: VNode[], into: VNode[] = []): VNode[] {
  for (const node of nodes) {
    if (node.type === Fragment) flatten(node.children as VNode[], into);
    else into.push(node);
  }
  return into;
}

export default defineComponent({
  name: "ZxCard",
  props: cardProps,
  emits: {
    /** 按下关闭按钮,移除卡片由调用方完成。 */
    dismiss: () => true,
  },
  setup(props, { slots, emit }) {
    const group = inject(cardGroupKey, null);
    const titleId = useId();
    provide(cardTitleKey, titleId);

    return () => {
      const children = slots.default?.() ?? [];
      const parts = flatten(children);
      const image = parts.find((part) => part.type === CardImage);
      const options: CardOptions = {
        href: props.href,
        external: props.external,
        clickable: Boolean(props.onClick),
        label: props.label,
        selected: props.selected,
        disabled: props.disabled,
        dismissible: props.dismissible,
        dismissOnHover: props.dismissOnHover,
        size: props.size,
        image: image !== undefined,
      };
      const state = cardState(options, group);

      return h("div", cardAttrs(options, group), [
        props.selected ? h("span", { ...cardPartAttrs("fill"), "aria-hidden": "true" }) : null,
        state.overlay
          ? h(state.overlay, { ...cardOverlayAttrs(options, titleId), ...state.native, onClick: props.onClick })
          : null,
        ...(image && state.orientation === "inline"
          ? [image, h("div", cardPartAttrs("column"), parts.filter((part) => part !== image))]
          : children),
        props.dismissible
          ? h("button", { ...cardDismissAttrs(), onClick: () => emit("dismiss") }, [h(Icon, { glyph: close })])
          : null,
      ]);
    };
  },
});
