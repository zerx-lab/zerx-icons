import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/table-of-contents.css";
import { cx } from "@zerx-ui/core/attrs";
import {
  headingsBehavior,
  tocAttrs,
  tocBehavior,
  tocLinkAttrs,
  type TocItem,
  type TocSide,
} from "@zerx-ui/core/table-of-contents";
import { useEffect, useState, type ComponentPropsWithRef, type ReactNode, type RefObject } from "react";
import { reactProps, useBehavior, useMergedRefs } from "./adapter.ts";
import { Tooltip } from "./tooltip.tsx";

export type { TocSide as TableOfContentsSide } from "@zerx-ui/core/table-of-contents";

export type TableOfContentsItem = TocItem<ReactNode>;

export interface TableOfContentsProps extends Omit<ComponentPropsWithRef<"nav">, "children"> {
  items: readonly TableOfContentsItem[];
  side?: TocSide;
  activeId?: string | null;
  onActiveChange?: (id: string | null) => void;
  label?: string;
}

export function TableOfContents(props: TableOfContentsProps): ReactNode {
  if (props.items.length === 0) return null;
  return <Contents {...props} />;
}

function Contents({
  items,
  side = "left",
  activeId,
  onActiveChange,
  label,
  className,
  ref,
  ...props
}: TableOfContentsProps): ReactNode {
  const [cut, setCut] = useState<string | null>(null);
  const [behaviorRef] = useBehavior(tocBehavior, {
    items,
    side,
    activeId,
    onActiveChange,
    onCutChange: setCut,
  });
  const rootRef = useMergedRefs<HTMLElement>(behaviorRef, ref);
  const attrs = reactProps(tocAttrs({ label, side }));
  return (
    <nav {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
      <div data-part="panel">
        <div data-part="surface" aria-hidden="true" />
        <div data-part="viewport">
          <div data-part="list">
            <div data-part="highlight" aria-hidden="true" />
            <ul>
              {items.map((item) => (
                <li key={item.id}>
                  <Tooltip
                    content={item.label}
                    side={side === "left" ? "right" : "left"}
                    hoverable={false}
                    open={cut === item.id ? undefined : false}
                  >
                    <a href={`#${item.id}`} {...reactProps(tocLinkAttrs({ id: item.id, level: item.level }))}>
                      <span data-part="bar" aria-hidden="true" />
                      <span data-part="label">
                        <span aria-hidden="true">{item.label}</span>
                        <span>{item.label}</span>
                      </span>
                    </a>
                  </Tooltip>
                </li>
              ))}
            </ul>
          </div>
        </div>
      </div>
    </nav>
  );
}

export type TableOfContentsAnchorProps = ComponentPropsWithRef<"div"> & { id: string };

export function TableOfContentsAnchor(props: TableOfContentsAnchorProps): ReactNode {
  return <div {...props} />;
}

/** 从 `container` 里的标题读出目录条目,内容变化时更新。 */
export function useHeadings(container: RefObject<Element | null>, selector?: string): TocItem[] {
  const [items, setItems] = useState<TocItem[]>([]);
  useEffect(() => {
    if (!container.current) return;
    const watching = headingsBehavior(container.current, { selector, onChange: setItems });
    return watching.destroy;
  }, [container, selector]);
  return items;
}
