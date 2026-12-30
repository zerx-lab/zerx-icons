import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/chat-message.css";
import { cx } from "@zerx-ui/core/attrs";
import {
  chatMessageAttrs,
  chatMessageBehavior,
  chatMessageHasMeta,
  type ChatMessageOptions,
} from "@zerx-ui/core/chat-message";
import type { HTMLAttributes, ReactNode, Ref } from "react";
import { reactProps, useBehavior, useMergedRefs } from "./adapter.ts";
import { FileThumbnail, type ThumbnailFile } from "./file-thumbnail.tsx";

export type { ChatMessageFrom, ChatMessageSize } from "@zerx-ui/core/chat-message";

export interface ChatMessageProps extends HTMLAttributes<HTMLDivElement>, ChatMessageOptions {
  files?: readonly ThumbnailFile[];
  time?: ReactNode;
  actions?: ReactNode;
  ref?: Ref<HTMLDivElement>;
}

export function ChatMessage({
  from,
  children,
  files,
  thumbnailSize = 64,
  time,
  actions,
  animateEntrance,
  size,
  className,
  ref,
  ...props
}: ChatMessageProps): ReactNode {
  const [behaviorRef] = useBehavior(chatMessageBehavior, { animateEntrance });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(chatMessageAttrs({ from, size }));
  const timed = from === "user" && Boolean(time);
  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
      {files && files.length > 0 && (
        <div data-part="attachments">
          {files.map((file, index) => (
            <FileThumbnail key={index} file={file} size={thumbnailSize} />
          ))}
        </div>
      )}
      {children !== undefined && children !== null && children !== false && children !== "" && (
        <div data-part="body" dir="auto">
          {children}
        </div>
      )}
      {chatMessageHasMeta({ from, time: timed, actions: Boolean(actions) }) && (
        <div data-part="meta">
          {timed && <span data-part="time">{time}</span>}
          {actions && <div data-part="actions">{actions}</div>}
        </div>
      )}
    </div>
  );
}
