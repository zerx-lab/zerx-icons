import type { TocItem, TocSide } from "@zerx-ui/core/table-of-contents";
import type { ExtractPublicPropTypes, PropType } from "vue";

/** 富文本标签用 `#label="{ item }"` 插槽渲染。 */
export type TableOfContentsItem = TocItem;

export const tableOfContentsProps = {
  items: { type: Array as PropType<readonly TableOfContentsItem[]>, required: true as const },
  side: { type: String as PropType<TocSide>, default: "left" },
  /** 受控的当前项,可用 `v-model:activeId`;`null` 不标任何项。 */
  activeId: { type: String as PropType<string | null>, default: undefined },
  label: String,
};

export const tableOfContentsAnchorProps = {
  id: { type: String, required: true as const },
};

export type TableOfContentsProps = ExtractPublicPropTypes<typeof tableOfContentsProps>;
export type TableOfContentsAnchorProps = ExtractPublicPropTypes<typeof tableOfContentsAnchorProps>;
