import { Button, ChatMessage } from "@zerx-ui/solid";
import { mergeProps, Show } from "solid-js";
import { photo } from "../input-message/sample-files.ts";

interface Props {
  from?: "user" | "assistant";
  text?: string;
  time?: string;
  actions?: boolean;
  files?: boolean;
  thumbnailSize?: number;
  animateEntrance?: boolean;
}

export default function Playground(input: Props) {
  const props = mergeProps(
    {
      from: "user" as const,
      text: "This one is from you.",
      time: "Monday 9:12 AM",
      actions: true,
      files: false,
      thumbnailSize: 64,
      animateEntrance: true,
    },
    input,
  );

  return (
    <div style={{ display: "flex", "flex-direction": "column", width: "100%", "max-width": "480px" }}>
      {/* 进场只在挂载时播放,换了开关或发送方就重新挂载。 */}
      <Show when={`${props.from}-${props.animateEntrance}`} keyed>
        {(_key) => (
          <ChatMessage
            from={props.from}
            time={props.time || undefined}
            files={props.files ? [photo] : undefined}
            thumbnailSize={props.thumbnailSize}
            animateEntrance={props.animateEntrance}
            actions={
              props.actions && (
                <Button variant="ghost" size="icon-compact" label="Copy message">
                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M11 9h7a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-7a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2zM5 15a1 1 0 0 1-1-1V6a2 2 0 0 1 2-2h8a1 1 0 0 1 1 1" />
                  </svg>
                </Button>
              )
            }
          >
            {props.text}
          </ChatMessage>
        )}
      </Show>
    </div>
  );
}
