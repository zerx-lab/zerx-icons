import { cx } from "@zerx-ui/core/attrs";
import {
  breadcrumbAttrs,
  breadcrumbBehavior,
  breadcrumbButtonAttrs,
  breadcrumbCrumbBehavior,
  breadcrumbEllipsisAttrs,
  breadcrumbItemAttrs,
  breadcrumbLinkAttrs,
  breadcrumbListAttrs,
  breadcrumbListBehavior,
  breadcrumbPageAttrs,
  breadcrumbSeparatorAttrs,
  type BreadcrumbOptions,
} from "@zerx-ui/core/breadcrumb";
import { chevronRight, dots } from "@zerx-ui/core/glyphs";
import {
  children,
  createContext,
  createMemo,
  createSignal,
  Index,
  mergeProps,
  Show,
  splitProps,
  useContext,
  type Accessor,
  type JSX,
} from "solid-js";
import { isServer } from "solid-js/web";
import { createBehavior, domAttrs, mergeRefs, type SlotProps } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import { MenuContext } from "./menu.tsx";
import { Tooltip } from "./tooltip.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/breadcrumb.css";

export { BREADCRUMB_MENU, type BreadcrumbSize } from "@zerx-ui/core/breadcrumb";

/** `null` 去掉分隔符,`undefined` 用默认 chevron。每读一次新建一份节点。 */
const SeparatorContext = createContext<Accessor<JSX.Element>>(() => undefined);

export type BreadcrumbProps = JSX.HTMLAttributes<HTMLElement> & BreadcrumbOptions & { separator?: JSX.Element };

export function Breadcrumb(props: BreadcrumbProps): JSX.Element {
  const [local, rest] = splitProps(props, ["label", "size", "separator", "class", "children", "ref"]);
  const behavior = createBehavior(breadcrumbBehavior, () => undefined);
  const kind = createMemo(() => {
    const separator = local.separator;
    return separator === undefined ? "chevron" : separator === null ? "none" : "custom";
  });
  return (
    <SeparatorContext.Provider value={() => local.separator}>
      <nav
        {...rest}
        {...domAttrs(breadcrumbAttrs({ label: local.label, size: local.size, separator: kind() }))}
        class={cx("zx-breadcrumb", local.class)}
        ref={mergeRefs(behavior.ref, local.ref)}
      >
        <div data-part="highlight" aria-hidden="true" />
        {local.children}
      </nav>
    </SeparatorContext.Provider>
  );
}

export type BreadcrumbListProps = JSX.OlHTMLAttributes<HTMLOListElement> & {
  count?: number;
  onHiddenChange?: (hidden: number) => void;
};

export function BreadcrumbList(props: BreadcrumbListProps): JSX.Element {
  const [local, rest] = splitProps(props, ["count", "onHiddenChange", "children", "ref"]);
  const behavior = createBehavior(breadcrumbListBehavior, () => ({
    count: local.count,
    onHiddenChange: (hidden: number) => local.onHiddenChange?.(hidden),
  }));
  return (
    <ol
      {...rest}
      {...(domAttrs(breadcrumbListAttrs()) as JSX.OlHTMLAttributes<HTMLOListElement>)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      {local.children}
    </ol>
  );
}

export function BreadcrumbItem(props: JSX.LiHTMLAttributes<HTMLLIElement>): JSX.Element {
  return <li {...props} {...(domAttrs(breadcrumbItemAttrs()) as JSX.LiHTMLAttributes<HTMLLIElement>)} />;
}

/** 图标原样,相邻的文字合并进一个可截断的部件;`text` 是给 tooltip 的全名。 */
function createCrumbContent(source: Accessor<JSX.Element>) {
  const separator = createMemo(useContext(SeparatorContext));
  const resolved = children(source);
  const parts = createMemo(() => {
    const segments: JSX.Element[] = [];
    let run = "";
    let text = "";
    const flush = () => {
      if (run !== "") segments.push(run);
      run = "";
    };
    for (const child of resolved.toArray()) {
      if (typeof child === "string" || typeof child === "number") {
        run += child;
        text += child;
      } else if (child !== null && child !== undefined && typeof child !== "boolean") {
        flush();
        segments.push(child);
      }
    }
    flush();
    return { segments, text };
  });
  const content = (
    <>
      <Index each={parts().segments}>
        {(segment) => (
          <Show when={typeof segment() === "string"} fallback={segment()}>
            <span data-part="label">{segment()}</span>
          </Show>
        )}
      </Index>
      <Show when={separator() !== null}>
        <span {...domAttrs(breadcrumbSeparatorAttrs({ chevron: separator() === undefined }))}>
          <Show when={separator() !== undefined} fallback={<Icon glyph={chevronRight} />}>
            {separator()}
          </Show>
        </span>
      </Show>
    </>
  );
  return { content, resolved, text: () => parts().text };
}

/** 指针进入或聚焦时记下文字是否被截断。 */
function createCrumb() {
  const [cut, setCut] = createSignal(false);
  const behavior = createBehavior(breadcrumbCrumbBehavior, () => ({ onCutChange: setCut }));
  return { cut, ref: behavior.ref };
}

/** 有文字的 crumb 包一层 tooltip,只在被截断且自己的菜单没开时放行。 */
function CutTooltip(props: { text: string; cut: boolean; menuOpen?: boolean; children: JSX.Element }): JSX.Element {
  const element = children(() => props.children);
  return (
    <Show when={props.text !== ""} fallback={element()}>
      <Tooltip content={props.text} side="bottom" open={props.cut && !props.menuOpen ? undefined : false}>
        {element()}
      </Tooltip>
    </Show>
  );
}

export type BreadcrumbLinkProps = JSX.AnchorHTMLAttributes<HTMLAnchorElement> & {
  /** 不渲染 `<a>`,把属性(含内容 `children`)交给这个函数返回的元素,如路由库的链接。 */
  asChild?: (props: SlotProps) => JSX.Element;
};

export function BreadcrumbLink(props: BreadcrumbLinkProps): JSX.Element {
  const [local, rest] = splitProps(props, ["asChild", "children", "ref"]);
  const { content, text } = createCrumbContent(() => local.children);
  const crumb = createCrumb();
  const merged = mergeProps(rest, domAttrs(breadcrumbLinkAttrs()), {
    ref: mergeRefs(crumb.ref, local.ref),
    children: content,
  });
  return (
    <CutTooltip text={text()} cut={crumb.cut()}>
      {local.asChild ? (
        local.asChild(merged as unknown as SlotProps)
      ) : (
        <a {...(merged as JSX.AnchorHTMLAttributes<HTMLAnchorElement>)} />
      )}
    </CutTooltip>
  );
}

export type BreadcrumbButtonProps = JSX.ButtonHTMLAttributes<HTMLButtonElement> & { label?: string };

export function BreadcrumbButton(props: BreadcrumbButtonProps): JSX.Element {
  const menu = useContext(MenuContext);
  const [local, rest] = splitProps(props, ["label", "disabled", "children", "ref"]);
  const { content, resolved, text } = createCrumbContent(() => local.children);
  const crumb = createCrumb();
  /** 只放了省略号:给默认的可访问名称。 */
  const ellipsisOnly = () => {
    if (isServer) return false;
    const nodes = resolved.toArray();
    const node = nodes[0];
    return nodes.length === 1 && node instanceof Element && node.getAttribute("data-part") === "ellipsis";
  };
  return (
    <CutTooltip
      text={text()}
      cut={crumb.cut()}
      menuOpen={rest["aria-expanded"] === true || rest["aria-expanded"] === "true" || menu?.open()}
    >
      <button
        {...rest}
        {...domAttrs(
          breadcrumbButtonAttrs({ label: local.label, ellipsisOnly: ellipsisOnly(), disabled: local.disabled }),
        )}
        ref={mergeRefs(crumb.ref, local.ref)}
      >
        {content}
      </button>
    </CutTooltip>
  );
}

export function BreadcrumbPage(props: JSX.HTMLAttributes<HTMLSpanElement>): JSX.Element {
  const [local, rest] = splitProps(props, ["children", "ref"]);
  const { content, text } = createCrumbContent(() => local.children);
  const crumb = createCrumb();
  return (
    <CutTooltip text={text()} cut={crumb.cut()}>
      <span {...rest} {...domAttrs(breadcrumbPageAttrs())} ref={mergeRefs(crumb.ref, local.ref)}>
        {content}
      </span>
    </CutTooltip>
  );
}

export function BreadcrumbEllipsis(props: JSX.HTMLAttributes<HTMLSpanElement>): JSX.Element {
  return (
    <span {...props} {...domAttrs(breadcrumbEllipsisAttrs())}>
      <Icon glyph={dots} />
      <span data-part="sr">More</span>
    </span>
  );
}
