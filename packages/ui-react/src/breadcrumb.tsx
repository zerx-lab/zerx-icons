import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/breadcrumb.css";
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
  type BreadcrumbListOptions,
  type BreadcrumbOptions,
} from "@zerx-ui/core/breadcrumb";
import { chevronRight, dots } from "@zerx-ui/core/glyphs";
import {
  Children,
  cloneElement,
  createContext,
  isValidElement,
  useContext,
  useState,
  type ComponentPropsWithRef,
  type ReactElement,
  type ReactNode,
  type Ref,
} from "react";
import { flushSync } from "react-dom";
import { Slot, reactProps, useBehavior, useMergedRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import { Tooltip } from "./tooltip.tsx";

export { BREADCRUMB_MENU, type BreadcrumbSize } from "@zerx-ui/core/breadcrumb";

/** `null` 去掉分隔符,`undefined` 用默认 chevron。 */
const SeparatorContext = createContext<ReactNode>(undefined);

export type BreadcrumbProps = ComponentPropsWithRef<"nav"> & BreadcrumbOptions & { separator?: ReactNode };

export function Breadcrumb({ label, size, separator, className, children, ref, ...props }: BreadcrumbProps): ReactNode {
  const [behaviorRef] = useBehavior(breadcrumbBehavior, undefined);
  const rootRef = useMergedRefs<HTMLElement>(behaviorRef, ref);
  const kind = separator === undefined ? "chevron" : separator === null ? "none" : "custom";
  const attrs = reactProps(breadcrumbAttrs({ label, size, separator: kind }));
  return (
    <SeparatorContext value={separator}>
      <nav {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
        <div data-part="highlight" aria-hidden="true" />
        {children}
      </nav>
    </SeparatorContext>
  );
}

export type BreadcrumbListProps = ComponentPropsWithRef<"ol"> & {
  count?: number;
  onHiddenChange?: (hidden: number) => void;
};

export function BreadcrumbList({ count, onHiddenChange, ref, ...props }: BreadcrumbListProps): ReactNode {
  const options: BreadcrumbListOptions = {
    count,
    onHiddenChange: (hidden, resized) => {
      // 尺寸变化引起的折叠要在这一帧绘制前应用。
      if (resized) flushSync(() => onHiddenChange?.(hidden));
      else onHiddenChange?.(hidden);
    },
  };
  const [behaviorRef] = useBehavior(breadcrumbListBehavior, options);
  const rootRef = useMergedRefs<HTMLOListElement>(behaviorRef, ref);
  // `Attrs` 的 `type` 是按钮的取值,与 `<ol>` 的不兼容;这里没有写它。
  return <ol {...props} {...(reactProps(breadcrumbListAttrs()) as ComponentPropsWithRef<"ol">)} ref={rootRef} />;
}

export function BreadcrumbItem(props: ComponentPropsWithRef<"li">): ReactNode {
  return <li {...props} {...reactProps(breadcrumbItemAttrs())} />;
}

/** 图标原样,相邻的文字合并进一个可截断的部件;`text` 是给 tooltip 的全名。 */
function useCrumbContent(children: ReactNode): { content: ReactNode; text: string } {
  const separator = useContext(SeparatorContext);
  const nodes: ReactNode[] = [];
  let run = "";
  let text = "";
  const flush = () => {
    if (run === "") return;
    nodes.push(
      <span key={`label-${nodes.length}`} data-part="label">
        {run}
      </span>,
    );
    run = "";
  };
  for (const child of Children.toArray(children)) {
    if (typeof child === "string" || typeof child === "number") {
      run += child;
      text += child;
    } else {
      flush();
      nodes.push(child);
    }
  }
  flush();
  return {
    content: (
      <>
        {nodes}
        {separator !== null && (
          <span {...reactProps(breadcrumbSeparatorAttrs({ chevron: separator === undefined }))}>
            {separator === undefined ? <Icon glyph={chevronRight} /> : separator}
          </span>
        )}
      </>
    ),
    text,
  };
}

/** 有文字的 crumb 包一层 tooltip,只在被截断且自己的菜单没开时放行。 */
function CutTooltip({
  text,
  menuOpen,
  children,
  ref,
}: {
  text: string;
  menuOpen?: boolean;
  children: (ref: Ref<HTMLElement>) => ReactElement;
  ref: Ref<HTMLElement> | undefined;
}): ReactNode {
  const [cut, setCut] = useState(false);
  const [behaviorRef] = useBehavior(breadcrumbCrumbBehavior, { onCutChange: setCut });
  const rootRef = useMergedRefs<HTMLElement>(behaviorRef, ref);
  const element = children(rootRef);
  if (text === "") return element;
  return (
    <Tooltip content={text} side="bottom" open={cut && !menuOpen ? undefined : false}>
      {element}
    </Tooltip>
  );
}

export type BreadcrumbLinkProps = ComponentPropsWithRef<"a"> & { asChild?: boolean };

export function BreadcrumbLink({ asChild = false, children, ref, ...props }: BreadcrumbLinkProps): ReactNode {
  const child = asChild ? (Children.only(children) as ReactElement<{ children?: ReactNode }>) : null;
  const { content, text } = useCrumbContent(child ? child.props.children : children);
  const attrs = reactProps(breadcrumbLinkAttrs());
  return (
    <CutTooltip text={text} ref={ref as Ref<HTMLElement> | undefined}>
      {(rootRef) =>
        child ? (
          <Slot {...props} {...attrs} ref={rootRef}>
            {cloneElement(child, { children: content })}
          </Slot>
        ) : (
          <a {...props} {...attrs} ref={rootRef as Ref<HTMLAnchorElement>}>
            {content}
          </a>
        )
      }
    </CutTooltip>
  );
}

export type BreadcrumbButtonProps = ComponentPropsWithRef<"button"> & { label?: string };

export function BreadcrumbButton({ label, disabled, children, ref, ...props }: BreadcrumbButtonProps): ReactNode {
  const ellipsisOnly = isValidElement(children) && children.type === BreadcrumbEllipsis;
  const { content, text } = useCrumbContent(children);
  const attrs = reactProps(breadcrumbButtonAttrs({ label, ellipsisOnly, disabled }));
  return (
    <CutTooltip
      text={text}
      menuOpen={props["aria-expanded"] === true || props["aria-expanded"] === "true"}
      ref={ref as Ref<HTMLElement> | undefined}
    >
      {(rootRef) => (
        <button {...props} {...attrs} ref={rootRef as Ref<HTMLButtonElement>}>
          {content}
        </button>
      )}
    </CutTooltip>
  );
}

export function BreadcrumbPage({ children, ref, ...props }: ComponentPropsWithRef<"span">): ReactNode {
  const { content, text } = useCrumbContent(children);
  const attrs = reactProps(breadcrumbPageAttrs());
  return (
    <CutTooltip text={text} ref={ref as Ref<HTMLElement> | undefined}>
      {(rootRef) => (
        <span {...props} {...attrs} ref={rootRef}>
          {content}
        </span>
      )}
    </CutTooltip>
  );
}

export function BreadcrumbEllipsis(props: ComponentPropsWithRef<"span">): ReactNode {
  return (
    <span {...props} {...reactProps(breadcrumbEllipsisAttrs())}>
      <Icon glyph={dots} />
      <span data-part="sr">More</span>
    </span>
  );
}
