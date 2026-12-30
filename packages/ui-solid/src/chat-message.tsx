import { cx } from "@zerx-ui/core/attrs";
import {
  chatMessageAttrs,
  chatMessageBehavior,
  chatMessageHasMeta,
  type ChatMessageFrom,
  type ChatMessageOptions,
  type ChatMessageSize,
} from "@zerx-ui/core/chat-message";
import { children, Index, Show, splitProps, type JSX } from "solid-js";
import { createBehavior, domAttrs, mergeRefs } from "./adapter.ts";
import { FileThumbnail, type ThumbnailFile } from "./file-thumbnail.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/chat-message.css";

export type { ChatMessageFrom, ChatMessageSize };

export type ChatMessageProps = JSX.HTMLAttributes<HTMLDivElement> &
  ChatMessageOptions & {
    files?: readonly ThumbnailFile[];
    time?: JSX.Element;
    actions?: JSX.Element;
  };

export function ChatMessage(props: ChatMessageProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "from",
    "children",
    "files",
    "thumbnailSize",
    "time",
    "actions",
    "animateEntrance",
    "size",
    "class",
    "ref",
  ]);
  const behavior = createBehavior(chatMessageBehavior, () => ({ animateEntrance: local.animateEntrance }));
  // 节点类的 prop 每读一次就新建一份 DOM,先解析成一份。
  const body = children(() => local.children);
  const time = children(() => local.time);
  const actions = children(() => local.actions);
  const hasBody = () => {
    const content = body();
    return content !== undefined && content !== null && content !== false && content !== "";
  };
  const timed = () => local.from === "user" && Boolean(time());

  return (
    <div
      {...rest}
      {...domAttrs(chatMessageAttrs({ from: local.from, size: local.size }))}
      class={cx("zx-chat-message", local.class)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <Show when={local.files?.length}>
        <div data-part="attachments">
          <Index each={local.files}>
            {(file) => <FileThumbnail file={file()} size={local.thumbnailSize ?? 64} />}
          </Index>
        </div>
      </Show>
      <Show when={hasBody()}>
        <div data-part="body" dir="auto">
          {body()}
        </div>
      </Show>
      <Show when={chatMessageHasMeta({ from: local.from, time: timed(), actions: Boolean(actions()) })}>
        <div data-part="meta">
          <Show when={timed()}>
            <span data-part="time">{time()}</span>
          </Show>
          <Show when={Boolean(actions())}>
            <div data-part="actions">{actions()}</div>
          </Show>
        </div>
      </Show>
    </div>
  );
}
