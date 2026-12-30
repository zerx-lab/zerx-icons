/**
 * 分区与分区标签。用渲染函数:分区要把标题和动作挑出来放进标题行,
 * 标签要把插槽里的文字归到一个可截断的部件里。
 */
import { chevronRight } from "@zerx-ui/core/glyphs";
import { sidebarPart } from "@zerx-ui/core/sidebar";
import { Comment, defineComponent, Fragment, h, inject, mergeProps, provide, useId, type VNode } from "vue";
import { useControllable } from "./adapter.ts";
import Icon from "./Icon.vue";
import { SidebarGroupAction } from "./sidebar-actions.ts";
import { sidebarGroupKey, sidebarGroupLabelProps, sidebarGroupProps } from "./sidebar.props.ts";
import SidebarGroupActions from "./SidebarGroupActions.vue";
import SidebarGroupBody from "./SidebarGroupBody.vue";
import { childContent, defined, splitLabel } from "./vnodes.ts";

export const SidebarGroupLabel = defineComponent({
  name: "ZxSidebarGroupLabel",
  inheritAttrs: false,
  props: sidebarGroupLabelProps,
  setup(props, { attrs, slots }) {
    const group = inject(sidebarGroupKey, null);
    return () => {
      const collapsible = group?.collapsible() === true;
      const content = (label: VNode[] | undefined) => {
        const { text, rest } = splitLabel(label);
        return [
          text ? h("span", { "data-part": "group-text" }, text) : null,
          ...rest,
          collapsible
            ? h("span", { "data-part": "group-chevron", "aria-hidden": "true" }, [h(Icon, { glyph: chevronRight })])
            : null,
        ];
      };
      const merged = mergeProps(
        attrs,
        defined({
          ...sidebarPart("group-label"),
          "aria-expanded": collapsible ? group.open() : undefined,
          "aria-controls": collapsible ? group.id : undefined,
        }),
        {
          onClick: (event: MouseEvent) => {
            if (!event.defaultPrevented && collapsible) group.toggle();
          },
        },
      );
      if (props.asChild) {
        const child = childContent(slots.default?.());
        return child ? child.render(merged, content(child.content)) : null;
      }
      return collapsible
        ? h("button", { ...merged, type: "button" }, content(slots.default?.()))
        : h("div", merged, content(slots.default?.()));
    };
  },
});

const HEADINGS: readonly unknown[] = [SidebarGroupLabel, SidebarGroupAction, SidebarGroupActions];

const hasHeading = (node: VNode): boolean =>
  HEADINGS.includes(node.type) || (node.type === Fragment && (node.children as VNode[]).some(hasHeading));

export const SidebarGroup = defineComponent({
  name: "ZxSidebarGroup",
  props: sidebarGroupProps,
  emits: {
    "update:open": (_open: boolean) => true,
    openChange: (_open: boolean) => true,
  },
  setup(props, { slots, emit }) {
    const open = useControllable<boolean>(
      () => props.open,
      props.defaultOpen,
      (next) => {
        emit("update:open", next);
        emit("openChange", next);
      },
    );
    const id = useId();
    provide(sidebarGroupKey, {
      collapsible: () => props.collapsible,
      open: () => open.value,
      toggle: () => {
        open.value = !open.value;
      },
      id,
    });

    return () => {
      const header: VNode[] = [];
      const body: VNode[] = [];
      // 只展开装着标题的 Fragment(`v-for`、`<slot />` 转发),其余原样保留,键不受影响。
      const visit = (node: VNode): void => {
        if (HEADINGS.includes(node.type)) header.push(node);
        else if (node.type === Fragment && hasHeading(node)) (node.children as VNode[]).forEach(visit);
        else if (node.type !== Comment) body.push(node);
      };
      slots.default?.().forEach(visit);

      return h(
        "div",
        {
          ...sidebarPart("group"),
          "data-collapsible": props.collapsible ? "" : undefined,
          "data-state": props.collapsible && !open.value ? "closed" : "open",
        },
        [
          header.length ? h("div", { "data-part": "group-header" }, header) : null,
          props.collapsible
            ? h(SidebarGroupBody, { open: open.value, id }, { default: () => body })
            : h(Fragment, body),
        ],
      );
    };
  },
});
