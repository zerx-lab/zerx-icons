import { signal, View } from "nsh";
import {
  Button,
  ChatMessage,
  InputMessage,
  InputMessageAttach,
  MessageScroller,
  MessageScrollerButton,
  MessageScrollerContent,
  MessageScrollerItem,
  type ThumbnailFile,
} from "zerx-ui-nsh";
import { brief, photo } from "./sample-files";

interface Sent {
  id: number;
  text: string;
  files: ThumbnailFile[];
}

export default function Attachments() {
  const value = signal("");
  const files = signal<ThumbnailFile[]>([photo, brief]);
  const sent = signal<Sent[]>([]);

  const reset = () => {
    value.set("");
    files.set([photo, brief]);
    sent.set([]);
  };

  return (
    <View class="w-full max-w-[520px] gap-2" style={{ height: 400 }}>
      <View class="flex-row justify-end">
        <Button variant="ghost" size="compact" onClick={reset}>
          Reset
        </Button>
      </View>
      <MessageScroller class="flex-1">
        <MessageScrollerContent class="gap-3 py-1">
          <Each of={sent()} key={(message) => message.id}>
            {(message) => (
              <MessageScrollerItem anchor>
                <ChatMessage from="user" files={message().files}>
                  {message().text}
                </ChatMessage>
              </MessageScrollerItem>
            )}
          </Each>
        </MessageScrollerContent>
        <MessageScrollerButton />
      </MessageScroller>
      <InputMessage
        value={value()}
        onValueChange={(event) => value.set(event.value)}
        files={files()}
        onFilesChange={(event) => files.set(event.files)}
        leftSlot={<InputMessageAttach />}
        onSend={(message) => {
          sent.set([...sent(), { id: sent().length, text: message.value, files: message.files }]);
          value.set("");
          files.set([]);
        }}
      />
    </View>
  );
}
