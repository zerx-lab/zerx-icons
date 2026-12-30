import type { ChatMessageFrom, ChatMessageSize } from "@zerx-ui/core/chat-message";
import type { ThumbnailFile } from "@zerx-ui/core/file-thumbnail";
import type { ExtractPublicPropTypes, PropType } from "vue";

export const chatMessageProps = {
  from: { type: String as PropType<ChatMessageFrom>, required: true as const },
  files: Array as PropType<readonly ThumbnailFile[]>,
  thumbnailSize: { type: Number, default: 64 },
  /** 只在用户消息上显示;富内容用 `time` 插槽。 */
  time: String,
  /** 默认 `true`。 */
  animateEntrance: { type: Boolean, default: undefined },
  size: String as PropType<ChatMessageSize>,
};

export type ChatMessageProps = ExtractPublicPropTypes<typeof chatMessageProps>;
