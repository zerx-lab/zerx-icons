import type { CodeBlockSize } from "@zerx-ui/core/code-block";
import type { ExtractPublicPropTypes, PropType } from "vue";

export const codeBlockProps = {
  code: { type: String, required: true as const },
  language: String,
  /** 富内容用 `title` 插槽。 */
  title: String,
  /** 默认 `true`。 */
  highlight: { type: Boolean, default: undefined },
  lineNumbers: Boolean,
  wrap: Boolean,
  maxHeight: Number,
  hideHeader: Boolean,
  size: String as PropType<CodeBlockSize>,
};

export type CodeBlockProps = ExtractPublicPropTypes<typeof codeBlockProps>;
