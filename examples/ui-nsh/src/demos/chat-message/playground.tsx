import { View } from "nsh";
import { Button, ChatMessage, Icon } from "zerx-ui-nsh";
import { photo } from "../input-message/sample-files";

interface Props {
  from?: "user" | "assistant";
  text?: string;
  time?: string;
  actions?: boolean;
  files?: boolean;
  thumbnailSize?: number;
  animateEntrance?: boolean;
}

export default function Playground(props: Props) {
  const from = () => props.from ?? "user";
  const animate = () => props.animateEntrance ?? true;

  return (
    <View class="w-full max-w-[480px]">
      {/* 进场只在挂载时播放,换了开关或发送方就重新挂载。 */}
      <Each of={[`${from()}-${animate()}`]}>
        {() => (
          <ChatMessage
            from={from()}
            time={(props.time ?? "Monday 9:12 AM") || undefined}
            files={props.files ? [photo] : []}
            thumbnailSize={props.thumbnailSize ?? 64}
            animateEntrance={animate()}
            actions={
              (props.actions ?? true) ? (
                <Button variant="ghost" size="icon-compact" label="Copy message">
                  <Icon d="M11 9h7a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-7a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2zM5 15a1 1 0 0 1-1-1V6a2 2 0 0 1 2-2h8a1 1 0 0 1 1 1" />
                </Button>
              ) : undefined
            }
          >
            {props.text ?? "This one is from you."}
          </ChatMessage>
        )}
      </Each>
    </View>
  );
}
