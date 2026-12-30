import { cx } from "@zerx-ui/core/attrs";
import {
  tableAttrs,
  tableBehavior,
  tableCellAttrs,
  tableEmptyStyle,
  tableHeadAttrs,
  tableRowAttrs,
  type TableAlign,
  type TableBehaviorOptions,
  type TableSize,
} from "@zerx-ui/core/table";
import { children, createContext, createMemo, Show, splitProps, useContext, type Accessor, type JSX } from "solid-js";
import { createBehavior, domAttrs, mergeRefs } from "./adapter.ts";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/table.css";

export type { TableAlign, TableSize } from "@zerx-ui/core/table";

const EMPTY: ReadonlySet<number> = new Set();
const SelectionContext = createContext<Accessor<ReadonlySet<number>>>(() => EMPTY);

export type TableProps = JSX.HTMLAttributes<HTMLDivElement> & {
  size?: TableSize;
  selectedIndices?: number[];
  snapKey?: string | number;
};

/** DataTable 与 Table 之间的内部接口,不是公共 API。 */
export type TableFrameProps = TableProps &
  Omit<TableBehaviorOptions, "snapKey"> & {
    /** 随行高亮一起滑动的标记。 */
    marker?: JSX.Element;
    tableProps?: JSX.HTMLAttributes<HTMLTableElement>;
  };

export function TableFrame(props: TableFrameProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "size",
    "selectedIndices",
    "snapKey",
    "fastSelection",
    "openHead",
    "hideHeadHighlight",
    "onHighlightFrame",
    "marker",
    "tableProps",
    "class",
    "children",
    "ref",
  ]);
  const selected = createMemo(() => new Set(local.selectedIndices));
  const behavior = createBehavior(tableBehavior, () => ({
    snapKey: local.snapKey,
    fastSelection: local.fastSelection,
    openHead: local.openHead,
    hideHeadHighlight: local.hideHeadHighlight,
    onHighlightFrame: local.onHighlightFrame,
  }));
  const attrs = () => domAttrs(tableAttrs({ size: local.size }));
  return (
    <SelectionContext.Provider value={selected}>
      <div {...rest} {...attrs()} class={cx(attrs().class, local.class)} ref={mergeRefs(behavior.ref, local.ref)}>
        <div data-part="merge-layer" aria-hidden="true" />
        <div data-part="highlight" aria-hidden="true">
          {local.marker}
        </div>
        <div data-part="head-highlight" aria-hidden="true" />
        <table {...local.tableProps} data-part="table">
          {local.children}
        </table>
      </div>
    </SelectionContext.Provider>
  );
}

export function Table(props: TableProps): JSX.Element {
  return <TableFrame {...props} />;
}

export function TableHeader(props: JSX.HTMLAttributes<HTMLTableSectionElement>): JSX.Element {
  return <thead {...props} data-part="header" />;
}

export function TableBody(props: JSX.HTMLAttributes<HTMLTableSectionElement>): JSX.Element {
  return <tbody {...props} data-part="body" />;
}

export type TableRowProps = JSX.HTMLAttributes<HTMLTableRowElement> & {
  /** 表体行的序号;给了才参与高亮和选中。 */
  index?: number;
  /** 表头行:首行被选中时仍保留底线(吸顶表头)。 */
  keepRule?: boolean;
};

export function TableRow(props: TableRowProps): JSX.Element {
  // `children` 要单独写:和函数调用的展开混在一起时,属性一变子节点也会整批重建。
  const [local, rest] = splitProps(props, ["index", "keepRule", "children"]);
  const selection = useContext(SelectionContext);
  // 选中集合一变每行都会重算,结果没变的行不写 DOM。
  const selected = createMemo(() => local.index !== undefined && selection().has(local.index));
  return (
    <tr
      {...rest}
      {...domAttrs(tableRowAttrs({ index: local.index, selected: selected(), keepRule: local.keepRule }))}
    >
      {local.children}
    </tr>
  );
}

export type TableHeadProps = Omit<JSX.ThHTMLAttributes<HTMLTableCellElement>, "align" | "width" | "style"> & {
  /** 给了就参与表头格高亮。 */
  hoverIndex?: number;
  align?: TableAlign;
  width?: number;
  style?: JSX.CSSProperties;
};

export function TableHead(props: TableHeadProps): JSX.Element {
  const [local, rest] = splitProps(props, ["hoverIndex", "align", "width", "style", "children"]);
  return (
    <th
      {...rest}
      {...domAttrs(tableHeadAttrs({ hoverIndex: local.hoverIndex, align: local.align }))}
      // 定宽列三个都要给:只给宽度时自动表格布局仍会把它压窄。
      style={
        local.width === undefined
          ? local.style
          : {
              "inline-size": `${local.width}px`,
              "min-inline-size": `${local.width}px`,
              "max-inline-size": `${local.width}px`,
              ...local.style,
            }
      }
    >
      {local.children}
    </th>
  );
}

export type TableCellProps = Omit<JSX.TdHTMLAttributes<HTMLTableCellElement>, "align"> & {
  align?: TableAlign;
};

export function TableCell(props: TableCellProps): JSX.Element {
  const [local, rest] = splitProps(props, ["align", "children"]);
  return (
    <td {...rest} {...domAttrs(tableCellAttrs({ align: local.align }))}>
      {local.children}
    </td>
  );
}

export type TableEmptyProps = Omit<JSX.HTMLAttributes<HTMLTableRowElement>, "title"> & {
  columns: number;
  title?: string;
  description?: string;
  action?: JSX.Element;
  /** 占几行的高度。 */
  rows?: number;
};

export function TableEmpty(props: TableEmptyProps): JSX.Element {
  const [local, rest] = splitProps(props, ["columns", "title", "description", "action", "rows", "children"]);
  const action = children(() => local.action);
  return (
    <tr {...rest} data-part="empty-row">
      <td data-part="empty" colspan={local.columns} style={tableEmptyStyle(local.rows)}>
        <div data-part="empty-content">
          <Show when={local.title}>
            <p data-part="empty-title">{local.title}</p>
          </Show>
          <Show when={local.description}>
            <p data-part="empty-description">{local.description}</p>
          </Show>
          {local.children}
          <Show when={action()}>
            <div data-part="empty-action">{action()}</div>
          </Show>
        </div>
      </td>
    </tr>
  );
}
