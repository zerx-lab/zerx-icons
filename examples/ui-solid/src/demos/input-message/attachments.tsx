import {
  Button,
  ChatMessage,
  InputMessage,
  InputMessageAttach,
  MessageScroller,
  MessageScrollerButton,
  MessageScrollerContent,
  MessageScrollerItem,
} from "@zerx-ui/solid";
import { createSignal, For } from "solid-js";
import { brief, photo } from "./sample-files.ts";

interface Sent {
  id: number;
  text: string;
  files: File[];
}

export default function Attachments() {
  const [value, setValue] = createSignal("");
  const [files, setFiles] = createSignal([photo, brief]);
  const [sent, setSent] = createSignal<Sent[]>([]);

  const reset = () => {
    setValue("");
    setFiles([photo, brief]);
    setSent([]);
  };

  return (
    <div
      style={{
        display: "flex",
        "flex-direction": "column",
        gap: "8px",
        width: "100%",
        "max-width": "520px",
        height: "400px",
      }}
    >
      <div style={{ display: "flex", "justify-content": "flex-end" }}>
        <Button variant="ghost" size="compact" onClick={reset}>
          Reset
        </Button>
      </div>
      <MessageScroller style={{ flex: 1 }}>
        <MessageScrollerContent style={{ gap: "12px", padding: "4px 0" }}>
          <For each={sent()}>
            {(message) => (
              <MessageScrollerItem anchor>
                <ChatMessage from="user" files={message.files}>
                  {message.text}
                </ChatMessage>
              </MessageScrollerItem>
            )}
          </For>
        </MessageScrollerContent>
        <MessageScrollerButton />
      </MessageScroller>
      <InputMessage
        value={value()}
        onValueChange={setValue}
        files={files()}
        onFilesChange={setFiles}
        leftSlot={<InputMessageAttach />}
        onSend={(text, attached) => {
          setSent([...sent(), { id: sent().length, text, files: attached }]);
          setValue("");
          setFiles([]);
        }}
      />
    </div>
  );
}
