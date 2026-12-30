import type { InputMessageSize, InputMessageStatus, QueuedMessage } from "@zerx-ui/core/input-message";
import type { ExtractPublicPropTypes, PropType } from "vue";

export const inputMessageProps = {
  size: String as PropType<InputMessageSize>,
  value: String,
  defaultValue: { type: String, default: "" },
  placeholder: String,
  /** 文本框的无障碍名称。 */
  label: { type: String, default: "Message" },
  disabled: Boolean,
  minRows: { type: Number, default: 1 },
  maxRows: { type: Number, default: 8 },
  clickToFocus: { type: Boolean, default: true },
  sendLabel: String,
  files: Array as PropType<File[]>,
  /** 给了它(或监听了 `filesChange` / `update:files`)即启用附件。 */
  defaultFiles: Array as PropType<File[]>,
  accept: String,
  maxFiles: Number,
  filePreviewSize: { type: Number, default: 80 },
  status: String as PropType<InputMessageStatus>,
  queue: Array as PropType<QueuedMessage[]>,
  defaultQueue: Array as PropType<QueuedMessage[]>,
  showQueue: { type: Boolean, default: true },
  history: Array as PropType<readonly string[]>,
  placeholderSuggestion: String,
  suggestions: Array as PropType<readonly string[]>,
  /** 落在文本框上,不在外层。 */
  ariaDescribedby: String,
};

export const inputMessageAttachProps = {
  /** 仅收窄这次选择器接受的类型。 */
  accept: String,
  /** 无障碍名称与提示文字。 */
  label: { type: String, default: "Attach files" },
};

export type InputMessageProps = ExtractPublicPropTypes<typeof inputMessageProps>;
export type InputMessageAttachProps = ExtractPublicPropTypes<typeof inputMessageAttachProps>;
