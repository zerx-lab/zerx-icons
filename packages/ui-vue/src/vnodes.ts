/** 渲染函数组件要改写插槽内容时用的几个工具。 */
import { cloneVNode, Comment, createTextVNode, Fragment, h, Text, type Component, type Slots, type VNode } from "vue";

/** 展开 Fragment、去掉注释;相邻文字合并成一段并去掉首尾空白。 */
export function textRuns(nodes: VNode[] | undefined): (string | VNode)[] {
  const runs: (string | VNode)[] = [];
  let run = "";
  const flush = (): void => {
    const text = run.trim();
    if (text) runs.push(text);
    run = "";
  };
  const visit = (list: VNode[]): void => {
    for (const node of list) {
      if (node.type === Fragment) visit(node.children as VNode[]);
      else if (node.type === Text) run += node.children as string;
      // 手写渲染函数的元素子节点在挂载前还是裸字符串。
      else if (typeof node !== "object") run += String(node);
      else if (node.type !== Comment) {
        flush();
        runs.push(node);
      }
    }
  };
  visit(nodes ?? []);
  flush();
  return runs;
}

/** 侧栏的行与分区标签:文字归到一个可截断的标签里,其余元素保持原样。 */
export function splitLabel(nodes: VNode[] | undefined): { text: string; rest: VNode[] } {
  let text = "";
  const rest: VNode[] = [];
  for (const run of textRuns(nodes)) {
    if (typeof run === "string") text += run;
    else rest.push(run);
  }
  return { text, rest };
}

/** 值为 `undefined` 的属性去掉,合并时不盖掉使用者传的同名属性。 */
export function defined(attrs: Record<string, unknown>): Record<string, unknown> {
  const props: Record<string, unknown> = {};
  for (const key in attrs) if (attrs[key] !== undefined) props[key] = attrs[key];
  return props;
}

export interface ChildContent {
  /** 子元素(或子组件默认插槽)原有的内容。 */
  content: VNode[];
  /** 同一个子节点:合上 `attrs`,内容换成 `content`。 */
  render: (attrs: Record<string, unknown>, content: (VNode | string | null)[]) => VNode;
}

/**
 * `asChild` 且要改写子节点内容时用(只合属性用 `Slot`)。在渲染函数里调用。
 */
export function childContent(nodes: VNode[] | undefined): ChildContent | null {
  const child = textRuns(nodes).find((run): run is VNode => typeof run !== "string");
  if (!child) return null;
  const element = typeof child.type === "string";
  const content = element
    ? typeof child.children === "string"
      ? [createTextVNode(child.children)]
      : ((child.children ?? []) as VNode[])
    : ((child.children as Slots | null)?.default?.() ?? []);
  return {
    content,
    render(attrs, next) {
      const base = h(child.type as Component, child.props, element ? next : { default: () => next });
      // `ref` 要沿用原节点的:它绑着使用者那个组件实例。
      base.ref = child.ref;
      return cloneVNode(base, defined(attrs), true);
    },
  };
}
