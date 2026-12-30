import { Button, ChatMessage } from "@zerx-ui/react";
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

export default function Playground({
  from = "user",
  text = "This one is from you.",
  time = "Monday 9:12 AM",
  actions = true,
  files = false,
  thumbnailSize = 64,
  animateEntrance = true,
}: Props) {
  return (
    <div style={{ display: "flex", flexDirection: "column", width: "100%", maxWidth: 480 }}>
      <ChatMessage
        // 进场只在挂载时播放,换了开关或发送方就重新挂载。
        key={`${from}-${animateEntrance}`}
        from={from}
        time={time || undefined}
        files={files ? [photo] : undefined}
        thumbnailSize={thumbnailSize}
        animateEntrance={animateEntrance}
        actions={
          actions && (
            <Button variant="ghost" size="icon-compact" label="Copy message">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
                <path d="M11 9h7a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-7a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2zM5 15a1 1 0 0 1-1-1V6a2 2 0 0 1 2-2h8a1 1 0 0 1 1 1" />
              </svg>
            </Button>
          )
        }
      >
        {text}
      </ChatMessage>
    </div>
  );
}
