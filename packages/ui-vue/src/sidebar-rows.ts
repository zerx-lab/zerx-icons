/** 菜单行与子菜单行。用渲染函数:要把插槽里的文字归到一个可截断的部件里,`asChild` 时也一样。 */
import {
  sidebarDot,
  sidebarMenuButtonAttrs,
  sidebarMenuSubButtonAttrs,
  type SidebarDot,
} from "@zerx-ui/core/sidebar";
import { defineComponent, h, mergeProps, type Slots, type VNode } from "vue";
import { hasContent } from "./adapter.ts";
import { sidebarMenuButtonProps, sidebarMenuSubButtonProps } from "./sidebar.props.ts";
import { childContent, defined, splitLabel } from "./vnodes.ts";

function rowContent(label: VNode[] | undefined, slots: Slots, dot?: SidebarDot, unread?: boolean): (VNode | null)[] {
  const { text, rest } = splitLabel(label);
  const icon = slots.icon?.();
  const iconAttrs = { "data-part": "icon", "aria-hidden": "true" };
  return [
    hasContent(icon)
      ? h("span", iconAttrs, icon)
      : dot
        ? h("span", iconAttrs, [h("span", { "data-part": "dot", "data-dot": dot })])
        : null,
    text
      ? h("span", { "data-part": "label" }, [h("span", { "aria-hidden": "true" }, text), h("span", text)])
      : null,
    ...rest,
    unread ? h("span", { "data-part": "sr-only" }, ", unread") : null,
  ];
}

export const SidebarMenuButton = defineComponent({
  name: "ZxSidebarMenuButton",
  inheritAttrs: false,
  props: sidebarMenuButtonProps,
  emits: { click: (_event: MouseEvent) => true },
  setup(props, { attrs, slots, emit }) {
    return () => {
      const merged = mergeProps(attrs, defined({ ...sidebarMenuButtonAttrs(props) }), {
        onClick: (event: MouseEvent) => {
          if (props.disabled) event.preventDefault();
          else emit("click", event);
        },
      });
      const content = (label: VNode[] | undefined) =>
        rowContent(label, slots, sidebarDot(props.status, props.dot), props.status === "unread");
      if (props.asChild) {
        const child = childContent(slots.default?.());
        return child ? child.render(merged, content(child.content)) : null;
      }
      return h("button", { ...merged, type: "button" }, content(slots.default?.()));
    };
  },
});

export const SidebarMenuSubButton = defineComponent({
  name: "ZxSidebarMenuSubButton",
  inheritAttrs: false,
  props: sidebarMenuSubButtonProps,
  setup(props, { attrs, slots }) {
    return () => {
      const merged = mergeProps(attrs, defined({ ...sidebarMenuSubButtonAttrs(props) }));
      if (props.asChild) {
        const child = childContent(slots.default?.());
        return child ? child.render(merged, rowContent(child.content, slots)) : null;
      }
      const content = rowContent(slots.default?.(), slots);
      return props.href === undefined
        ? h("button", { ...merged, type: "button" }, content)
        : h("a", { ...merged, href: props.href }, content);
    };
  },
});
