import type { InputMessageSize, QueuedMessage } from "@zerx-ui/core/input-message";
import type { ExtractPublicPropTypes, PropType } from "vue";

export const queuedStackProps = {
  /** 排队消息,队首在前。 */
  queue: { type: Array as PropType<QueuedMessage[]>, required: true as const },
  /** 距容器底部的偏移,一般为输入框高度加 8。 */
  bottom: { type: Number, default: 0 },
  morphToMessage: Boolean,
  size: String as PropType<InputMessageSize>,
};

export type QueuedStackProps = ExtractPublicPropTypes<typeof queuedStackProps>;
