import type { TableAlign, TableSize } from "@zerx-ui/core/table";
import type { ComputedRef, ExtractPublicPropTypes, InjectionKey, PropType } from "vue";

export const tableProps = {
  size: String as PropType<TableSize>,
  /** 选中的表体行序号。 */
  selectedIndices: Array as PropType<number[]>,
  /** 增删上方行的同一次渲染里改变它,选中背景和高亮当帧跟着行跳到位。 */
  snapKey: [String, Number],
};

export const tableRowProps = {
  /** 表体行的序号;给了才参与高亮和选中。 */
  index: Number,
  /** 表头行:首行被选中时仍保留底线(吸顶表头)。 */
  keepRule: Boolean,
};

export const tableHeadProps = {
  /** 给了就参与表头格高亮。 */
  hoverIndex: Number,
  align: String as PropType<TableAlign>,
  width: Number,
};

export const tableCellProps = {
  align: String as PropType<TableAlign>,
};

export const tableEmptyProps = {
  columns: { type: Number, required: true as const },
  title: String,
  description: String,
  /** 占几行的高度。 */
  rows: Number,
};

export type TableProps = ExtractPublicPropTypes<typeof tableProps>;
export type TableRowProps = ExtractPublicPropTypes<typeof tableRowProps>;
export type TableHeadProps = ExtractPublicPropTypes<typeof tableHeadProps>;
export type TableCellProps = ExtractPublicPropTypes<typeof tableCellProps>;
export type TableEmptyProps = ExtractPublicPropTypes<typeof tableEmptyProps>;

/** 所在表格里选中的行序号。 */
export const tableSelectionKey: InjectionKey<ComputedRef<ReadonlySet<number>>> = Symbol("zx-table-selection");
