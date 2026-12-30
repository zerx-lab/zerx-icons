/**
 * 三种 crumb。用渲染函数:要把插槽里相邻的文字合并成一个可截断的部件,并在末尾补分隔符。
 */
import {
  breadcrumbButtonAttrs,
  breadcrumbCrumbBehavior,
  breadcrumbLinkAttrs,
  breadcrumbPageAttrs,
  breadcrumbSeparatorAttrs,
} from "@zerx-ui/core/breadcrumb";
import { chevronRight } from "@zerx-ui/core/glyphs";
import {
  defineComponent,
  h,
  inject,
  mergeProps,
  shallowRef,
  type VNode,
  type VNodeChild,
} from "vue";
import { useBehavior, type BehaviorBinding } from "./adapter.ts";
import {
  breadcrumbButtonProps,
  breadcrumbLinkProps,
  breadcrumbSeparatorKey,
} from "./breadcrumb.props.ts";
import BreadcrumbEllipsis from "./BreadcrumbEllipsis.vue";
import Icon from "./Icon.vue";
import Tooltip from "./Tooltip.vue";
import { childContent, defined, textRuns } from "./vnodes.ts";

interface Crumb {
  ref: BehaviorBinding<unknown>["ref"];
  /** 图标原样,文字合并进 `label`,末尾是分隔符;`text` 是给 tooltip 的全名。 */
  content: (runs: (string | VNode)[]) => { nodes: VNodeChild[]; text: string };
  /** 有文字的 crumb 包一层 tooltip,只在被截断且自己的菜单没开时放行。 */
  wrap: (text: string, menuOpen: boolean, element: () => VNode) => VNode;
}

/** 在 `setup` 里调用。 */
function useCrumb(): Crumb {
  const separator = inject(breadcrumbSeparatorKey, () => undefined);
  const cut = shallowRef(false);
  const onCutChange = (next: boolean): void => {
    cut.value = next;
  };
  const behavior = useBehavior(breadcrumbCrumbBehavior, () => ({ onCutChange }));

  return {
    ref: behavior.ref,
    content(runs) {
      let text = "";
      const nodes: VNodeChild[] = runs.map((run) => {
        if (typeof run !== "string") return run;
        text += run;
        return h("span", { "data-part": "label" }, run);
      });
      const custom = separator();
      if (custom !== null) {
        const chevron = custom === undefined;
        nodes.push(
          h("span", { ...breadcrumbSeparatorAttrs({ chevron }) }, chevron ? [h(Icon, { glyph: chevronRight })] : [custom]),
        );
      }
      return { nodes, text };
    },
    wrap(text, menuOpen, element) {
      if (text === "") return element();
      return h(
        Tooltip,
        { content: text, side: "bottom", open: cut.value && !menuOpen ? undefined : false },
        { default: element },
      );
    },
  };
}

export const BreadcrumbLink = defineComponent({
  name: "ZxBreadcrumbLink",
  inheritAttrs: false,
  props: breadcrumbLinkProps,
  setup(props, { attrs, slots }) {
    const crumb = useCrumb();
    return () => {
      const child = props.asChild ? childContent(slots.default?.()) : null;
      const { nodes, text } = crumb.content(textRuns(child ? child.content : slots.default?.()));
      const merged = () => mergeProps(attrs, { ...breadcrumbLinkAttrs(), ref: crumb.ref });
      return crumb.wrap(text, false, () =>
        child ? child.render(merged(), nodes as VNode[]) : h("a", merged(), nodes),
      );
    };
  },
});

export const BreadcrumbButton = defineComponent({
  name: "ZxBreadcrumbButton",
  inheritAttrs: false,
  props: breadcrumbButtonProps,
  setup(props, { attrs, slots }) {
    const crumb = useCrumb();
    return () => {
      const runs = textRuns(slots.default?.());
      const [first] = runs;
      const ellipsisOnly = runs.length === 1 && typeof first !== "string" && first?.type === BreadcrumbEllipsis;
      const { nodes, text } = crumb.content(runs);
      const menuOpen = attrs["aria-expanded"] === true || attrs["aria-expanded"] === "true";
      return crumb.wrap(text, menuOpen, () =>
        h(
          "button",
          mergeProps(attrs, {
            ...defined({ ...breadcrumbButtonAttrs({ label: props.label, ellipsisOnly, disabled: props.disabled }) }),
            ref: crumb.ref,
          }),
          nodes,
        ),
      );
    };
  },
});

export const BreadcrumbPage = defineComponent({
  name: "ZxBreadcrumbPage",
  inheritAttrs: false,
  setup(_props, { attrs, slots }) {
    const crumb = useCrumb();
    return () => {
      const { nodes, text } = crumb.content(textRuns(slots.default?.()));
      return crumb.wrap(text, false, () =>
        h("span", mergeProps(attrs, { ...breadcrumbPageAttrs(), ref: crumb.ref }), nodes),
      );
    };
  },
});
