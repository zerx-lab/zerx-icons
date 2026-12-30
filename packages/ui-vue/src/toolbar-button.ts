/**
 * `ToolbarButton`。用渲染函数:`asChild` 时要改写子节点的内容,给了 `label` 时外面包 `Tooltip`。
 */
import { buttonAttrs, buttonBehavior } from "@zerx-ui/core/button";
import { toolbarItemAttrs } from "@zerx-ui/core/toolbar";
import { defineComponent, h, mergeProps, type VNode } from "vue";
import { useBehavior } from "./adapter.ts";
import Button from "./Button.vue";
import { toolbarButtonProps, useToolbar } from "./toolbar.props.ts";
import Tooltip from "./Tooltip.vue";
import { childContent, defined } from "./vnodes.ts";

export default defineComponent({
  name: "ZxToolbarButton",
  inheritAttrs: false,
  props: toolbarButtonProps,
  setup(props, { attrs, slots }) {
    const toolbar = useToolbar();
    const press = useBehavior(buttonBehavior, () => ({ disabled: props.disabled, loading: props.loading }));

    /** `asChild`:唯一子元素(如链接)当工具栏项,外观与按钮相同。 */
    function asChild(): VNode | null {
      const child = childContent(slots.default?.());
      if (!child) return null;
      const merged = mergeProps(
        attrs,
        defined({
          ...toolbarItemAttrs(),
          ...buttonAttrs({
            variant: "ghost",
            disabled: props.disabled,
            loading: props.loading,
            active: props.active,
            label: props.label,
          }),
          "data-icon-only": props.label === undefined ? undefined : "",
          "aria-disabled": props.disabled ? "true" : undefined,
        }),
        { ref: press.ref },
      );
      return child.render(merged, [
        h("span", { "data-part": "surface", "aria-hidden": "true" }),
        h("span", { "data-part": "content" }, [
          h("span", { "data-part": props.label === undefined ? "label" : "icon" }, child.content),
          slots.trailingIcon
            ? h("span", { "data-part": "trailing-icon", "aria-hidden": "true" }, slots.trailingIcon())
            : null,
        ]),
      ]);
    }

    function item(): VNode | null {
      if (props.asChild) return asChild();
      const iconOnly = props.label !== undefined;
      const children: Record<string, () => unknown> = {};
      // 图标按钮的默认插槽当 `leadingIcon` 传,尺寸跟着外层走。
      const leading = iconOnly ? slots.default : slots.leadingIcon;
      if (leading) children.leadingIcon = leading;
      if (!iconOnly && slots.default) children.default = slots.default;
      if (slots.trailingIcon) children.trailingIcon = slots.trailingIcon;
      return h(
        Button,
        {
          ...attrs,
          ...toolbarItemAttrs(),
          variant: "ghost",
          loading: props.loading,
          disabled: props.disabled,
          active: props.active,
          ...(iconOnly ? { label: props.label, "data-icon-only": "" } : { shortcut: props.shortcut }),
        },
        children,
      );
    }

    return () => {
      if (props.label === undefined) return item();
      // 同时是下拉触发器时,菜单打开期间不叠 tooltip。
      const expanded = attrs["aria-expanded"] === true || attrs["aria-expanded"] === "true";
      return h(
        Tooltip,
        {
          content: props.label,
          shortcut: props.shortcut,
          side: toolbar.tooltipSide(),
          open: expanded ? false : undefined,
        },
        { default: item },
      );
    };
  },
});
