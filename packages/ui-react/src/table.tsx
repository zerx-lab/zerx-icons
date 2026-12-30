import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/table.css";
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
import {
  createContext,
  useContext,
  useMemo,
  type ComponentPropsWithRef,
  type CSSProperties,
  type ReactNode,
} from "react";
import { reactProps, useBehavior, useMergedRefs } from "./adapter.ts";

export type { TableAlign, TableSize } from "@zerx-ui/core/table";

const SelectionContext = createContext<ReadonlySet<number>>(new Set());

export interface TableProps extends ComponentPropsWithRef<"div"> {
  size?: TableSize;
  selectedIndices?: number[];
  snapKey?: string | number;
}

/** DataTable 与 Table 之间的内部接口,不是公共 API。 */
export interface TableFrameProps extends TableProps, Omit<TableBehaviorOptions, "snapKey"> {
  /** 随行高亮一起滑动的标记。 */
  marker?: ReactNode;
  tableProps?: ComponentPropsWithRef<"table">;
}

export function TableFrame({
  size,
  selectedIndices,
  snapKey,
  fastSelection,
  openHead,
  hideHeadHighlight,
  onHighlightFrame,
  marker,
  tableProps,
  className,
  children,
  ref,
  ...props
}: TableFrameProps): ReactNode {
  const selected = useMemo(() => new Set(selectedIndices), [selectedIndices]);
  const [behaviorRef] = useBehavior(tableBehavior, {
    snapKey,
    fastSelection,
    openHead,
    hideHeadHighlight,
    onHighlightFrame,
  });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(tableAttrs({ size }));
  return (
    <SelectionContext value={selected}>
      <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
        <div data-part="merge-layer" aria-hidden="true" />
        <div data-part="highlight" aria-hidden="true">
          {marker}
        </div>
        <div data-part="head-highlight" aria-hidden="true" />
        <table {...tableProps} data-part="table">
          {children}
        </table>
      </div>
    </SelectionContext>
  );
}

export function Table(props: TableProps): ReactNode {
  return <TableFrame {...props} />;
}

export function TableHeader(props: ComponentPropsWithRef<"thead">): ReactNode {
  return <thead {...props} data-part="header" />;
}

export function TableBody(props: ComponentPropsWithRef<"tbody">): ReactNode {
  return <tbody {...props} data-part="body" />;
}

export interface TableRowProps extends ComponentPropsWithRef<"tr"> {
  /** 表体行的序号;给了才参与高亮和选中。 */
  index?: number;
  /** 表头行:首行被选中时仍保留底线(吸顶表头)。 */
  keepRule?: boolean;
}

export function TableRow({ index, keepRule, ...props }: TableRowProps): ReactNode {
  const selection = useContext(SelectionContext);
  const selected = index !== undefined && selection.has(index);
  return <tr {...props} {...reactProps(tableRowAttrs({ index, selected, keepRule }))} />;
}

export interface TableHeadProps extends Omit<ComponentPropsWithRef<"th">, "align" | "width"> {
  /** 给了就参与表头格高亮。 */
  hoverIndex?: number;
  align?: TableAlign;
  width?: number;
}

export function TableHead({ hoverIndex, align, width, style, ...props }: TableHeadProps): ReactNode {
  return (
    <th
      {...props}
      {...reactProps(tableHeadAttrs({ hoverIndex, align }))}
      // 定宽列三个都要给:只给宽度时自动表格布局仍会把它压窄。
      style={width === undefined ? style : { inlineSize: width, minInlineSize: width, maxInlineSize: width, ...style }}
    />
  );
}

export interface TableCellProps extends Omit<ComponentPropsWithRef<"td">, "align"> {
  align?: TableAlign;
}

export function TableCell({ align, ...props }: TableCellProps): ReactNode {
  return <td {...props} {...reactProps(tableCellAttrs({ align }))} />;
}

export interface TableEmptyProps extends Omit<ComponentPropsWithRef<"tr">, "title"> {
  columns: number;
  title?: string;
  description?: string;
  action?: ReactNode;
  /** 占几行的高度。 */
  rows?: number;
}

export function TableEmpty({
  columns,
  title,
  description,
  action,
  rows,
  children,
  ...props
}: TableEmptyProps): ReactNode {
  return (
    <tr {...props} data-part="empty-row">
      <td data-part="empty" colSpan={columns} style={tableEmptyStyle(rows) as CSSProperties}>
        <div data-part="empty-content">
          {title && <p data-part="empty-title">{title}</p>}
          {description && <p data-part="empty-description">{description}</p>}
          {children}
          {action && <div data-part="empty-action">{action}</div>}
        </div>
      </td>
    </tr>
  );
}
