/** 分区与行的 24px 动作按钮。有下拉菜单的不挂 tooltip。 */
import { sidebarPart } from "@zerx-ui/core/sidebar";
import { defineComponent, h, mergeProps, type SetupContext, type VNode } from "vue";
import { Slot } from "./adapter.ts";
import { sidebarGroupActionProps, sidebarMenuActionProps } from "./sidebar.props.ts";
import Tooltip from "./Tooltip.vue";
import { defined } from "./vnodes.ts";

const emits = { click: (_event: MouseEvent) => true };

function render(
  name: "group-action" | "menu-action",
  props: { label?: string | undefined; asChild: boolean; showOnHover?: boolean },
  { attrs, slots, emit }: SetupContext<typeof emits>,
): VNode {
  const merged = mergeProps(
    attrs,
    defined({
      ...sidebarPart(name),
      "aria-label": props.label,
      "data-show-on-hover": props.showOnHover ? "" : undefined,
    }),
    {
      onClick: (event: MouseEvent) => {
        event.stopPropagation();
        emit("click", event);
      },
    },
  );
  const element = (): VNode =>
    props.asChild
      ? h(Slot, merged, { default: slots.default })
      : h("button", { type: "button", ...merged }, slots.default?.());
  if (props.label === undefined || attrs["aria-haspopup"]) return element();
  return h(Tooltip, { content: props.label }, { default: element });
}

export const SidebarGroupAction = defineComponent({
  name: "ZxSidebarGroupAction",
  inheritAttrs: false,
  props: sidebarGroupActionProps,
  emits,
  setup(props, context) {
    return () => render("group-action", props, context);
  },
});

export const SidebarMenuAction = defineComponent({
  name: "ZxSidebarMenuAction",
  inheritAttrs: false,
  props: sidebarMenuActionProps,
  emits,
  setup(props, context) {
    return () => render("menu-action", props, context);
  },
});
