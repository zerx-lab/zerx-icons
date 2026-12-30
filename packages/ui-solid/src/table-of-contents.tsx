import { cx } from "@zerx-ui/core/attrs";
import {
  headingsBehavior,
  tocAttrs,
  tocBehavior,
  tocLinkAttrs,
  type TocItem,
  type TocSide,
} from "@zerx-ui/core/table-of-contents";
import {
  createEffect,
  createMemo,
  createSignal,
  For,
  onCleanup,
  Show,
  splitProps,
  type Accessor,
  type JSX,
} from "solid-js";
import { createBehavior, domAttrs, mergeRefs } from "./adapter.ts";
import { Tooltip } from "./tooltip.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/table-of-contents.css";

export type { TocSide as TableOfContentsSide } from "@zerx-ui/core/table-of-contents";

/** `label` 在链接和 tooltip 里各渲染一次:不是纯文字时写成 getter,让每次读取新建节点。 */
export type TableOfContentsItem = TocItem<JSX.Element>;

export type TableOfContentsProps = Omit<JSX.HTMLAttributes<HTMLElement>, "children"> & {
  items: readonly TableOfContentsItem[];
  side?: TocSide;
  activeId?: string | null;
  onActiveChange?: (id: string | null) => void;
  label?: string;
};

export function TableOfContents(props: TableOfContentsProps): JSX.Element {
  return (
    <Show when={props.items.length > 0}>
      <Contents {...props} />
    </Show>
  );
}

function Contents(props: TableOfContentsProps): JSX.Element {
  const [local, rest] = splitProps(props, ["items", "side", "activeId", "onActiveChange", "label", "class", "ref"]);
  const [cut, setCut] = createSignal<string | null>(null);
  const side = () => local.side ?? "left";
  const behavior = createBehavior(tocBehavior, () => ({
    items: local.items,
    side: side(),
    activeId: local.activeId,
    onActiveChange: local.onActiveChange,
    onCutChange: setCut,
  }));
  // 按 id 复用链接节点:当前项和动画样式是行为写在节点上的。
  const ids = createMemo(() => local.items.map((item) => item.id));
  const byId = createMemo(() => new Map(local.items.map((item) => [item.id, item])));

  return (
    <nav
      {...rest}
      {...domAttrs(tocAttrs({ label: local.label, side: side() }))}
      class={cx("zx-toc", local.class)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <div data-part="panel">
        <div data-part="surface" aria-hidden="true" />
        <div data-part="viewport">
          <div data-part="list">
            <div data-part="highlight" aria-hidden="true" />
            <ul>
              <For each={ids()}>
                {(id) => {
                  // 删掉的行在销毁前还会读一次,留着上一份。
                  const item = createMemo<TableOfContentsItem>((previous) => byId().get(id) ?? previous, byId().get(id)!);
                  return (
                    <li>
                      <Tooltip
                        content={item().label}
                        side={side() === "left" ? "right" : "left"}
                        hoverable={false}
                        open={cut() === id ? undefined : false}
                      >
                        <a href={`#${id}`} {...domAttrs(tocLinkAttrs({ id, level: item().level }))}>
                          <span data-part="bar" aria-hidden="true" />
                          <span data-part="label">
                            <span aria-hidden="true">{item().label}</span>
                            <span>{item().label}</span>
                          </span>
                        </a>
                      </Tooltip>
                    </li>
                  );
                }}
              </For>
            </ul>
          </div>
        </div>
      </div>
    </nav>
  );
}

export type TableOfContentsAnchorProps = JSX.HTMLAttributes<HTMLDivElement> & { id: string };

export function TableOfContentsAnchor(props: TableOfContentsAnchorProps): JSX.Element {
  return <div {...props} />;
}

/** 从 `container()` 里的标题读出目录条目,内容变化时更新。 */
export function createHeadings(container: Accessor<Element | null | undefined>, selector?: string): Accessor<TocItem[]> {
  const [items, setItems] = createSignal<TocItem[]>([]);
  createEffect(() => {
    const element = container();
    if (!element) return;
    const watching = headingsBehavior(element, { selector, onChange: setItems });
    onCleanup(watching.destroy);
  });
  return items;
}
